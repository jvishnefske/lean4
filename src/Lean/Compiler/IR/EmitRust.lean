/-
Copyright (c) 2024 Lean Foundation
Released under Apache 2.0 license as described in the file LICENSE.
Authors: Lean Rust Backend Contributors

This module implements a pure Rust code generator for Lean 4. It translates
Lean's Intermediate Representation (IR) into idiomatic Rust code that executes
against the lean-runtime Rust library.

Architecture:
1. The generated Rust code is organized as a library crate
2. All heap-allocated Lean objects are represented as LeanValue enums
3. Function signatures follow the ownership model: owned vs borrowed parameters
4. Memory management is automatic via Rust's Drop and Clone traits
5. In-place updates (reset/reuse) are optimized using Rust's move semantics
-/

module Lean.Compiler.IR.EmitRust

prelude
public import Lean.Compiler.NameMangling
public import Lean.Compiler.IR.EmitUtil
public import Lean.Compiler.IR.NormIds
public import Lean.Compiler.IR.SimpCase
public import Lean.Compiler.IR.Boxing
public import Lean.Compiler.IR.CompilerM

public section

namespace Lean.IR.EmitRust
open ExplicitBoxing (requiresBoxedVersion mkBoxedName isBoxedName)

-- ============================================================================
-- Configuration and Context
-- ============================================================================

/-- Map join point identifiers to their parameter information -/
abbrev JPParamsMap := HashMap JPId (Array Param)

/-- Monadic context for code generation -/
structure Context where
  env        : Environment
  modName    : Name
  jpMap      : JPParamsMap := {}
  mainFn     : FunId := default
  mainParams : Array Param := #[]

/-- The code generation monad: accumulates Rust code as a string -/
abbrev M := ReaderT Context (EStateM String String)

-- ============================================================================
-- Helper Functions for Emitting Rust Code
-- ============================================================================

def getEnv : M Environment := Context.env <$> read

def getModName : M Name := Context.modName <$> read

def getDecl (n : Name) : M Decl := do
  let env ← getEnv
  match findEnvDecl env n with
  | some d => pure d
  | none   => throw s!"unknown declaration '{n}'"

/-- Emit a code fragment to the output buffer -/
@[inline]
def emit {α : Type} [ToString α] (a : α) : M Unit :=
  modify fun out => out ++ toString a

/-- Emit a code fragment with a trailing newline -/
@[inline]
def emitLn {α : Type} [ToString α] (a : α) : M Unit := do
  emit a; emit "\n"

/-- Emit multiple lines -/
def emitLns {α : Type} [ToString α] (as : List α) : M Unit :=
  as.forM fun a => emitLn a

/-- Emit with indentation -/
def emitIndent (depth : Nat) : M Unit :=
  emit (String.mk (List.replicate (depth * 4) ' '))

-- ============================================================================
-- Type Translation: Lean IR Types to Rust Types
-- ============================================================================

/-- Convert Lean IR types to Rust type expressions -/
def toRustType : IRType → String
  | IRType.float      => "f64"
  | IRType.float32    => "f32"
  | IRType.uint8      => "u8"
  | IRType.uint16     => "u16"
  | IRType.uint32     => "u32"
  | IRType.uint64     => "u64"
  | IRType.usize      => "usize"
  | IRType.object     => "LeanValue"
  | IRType.tagged     => "LeanValue"
  | IRType.tobject    => "LeanValue"
  | IRType.erased     => "LeanValue"
  | IRType.struct _ _ => panic! "struct types not yet supported"
  | IRType.union _ _  => panic! "union types not yet supported"

-- ============================================================================
-- Name Mangling and Conversion
-- ============================================================================

def throwInvalidExportName {α : Type} (n : Name) : M α :=
  throw s!"invalid export name '{n}'"

/-- Convert a Lean name to a valid Rust identifier -/
def toRustName (n : Name) : M String := do
  let env ← getEnv
  match getExportNameFor? env n with
  | some (.str .anonymous s) => pure s
  | some _                    => throwInvalidExportName n
  | none                      => if n == `main then pure "lean_main" else pure n.mangle

def emitRustName (n : Name) : M Unit :=
  toRustName n >>= emit

-- ============================================================================
-- Arguments and Parameters
-- ============================================================================

/-- Convert an IR argument to a Rust expression -/
def argToRustExpr (x : Arg) : String :=
  match x with
  | .var x => toString x
  | .erased => "LeanValue::Unit"  -- Erased arguments become unit

/-- Emit an argument as a Rust expression -/
def emitArg (x : Arg) : M Unit :=
  emit (argToRustExpr x)

-- ============================================================================
-- Code Generation for IR Constructs
-- ============================================================================

/-- Generate Rust code for an expression -/
def emitExpr (indent : Nat) (e : Expr) : M Unit := do
  match e with
  | Expr.var x =>
      emit s!"{x}"
  | Expr.lit v =>
      emitLit v
  | Expr.ctor cidx args =>
      emit "lean_runtime::alloc::allocate_ctor("
      emit cidx.1  -- type_id
      emit ", "
      emit cidx.2  -- ctor_idx
      emit ", vec!["
      for (i, arg) in args.toList.enum do
        if i > 0 then emit ", "
        emitArg arg
      emit "])"
  | Expr.proj cidx _fieldIdx x =>
      -- Field projection: x.proj(field_idx)
      emit "("
      emit x
      emit ").proj("
      emit _fieldIdx
      emit ").expect(\"field access out of bounds\")"
  | Expr.app f args =>
      -- Direct function call
      emitRustName f
      emit "("
      for (i, arg) in args.toList.enum do
        if i > 0 then emit ", "
        emitArg arg
      emit ")"
  | Expr.pap f args =>
      -- Partial application: create a closure
      emit "lean_runtime::alloc::allocate_closure("
      emit f.1  -- fn_id
      emit ", "
      emit args.length  -- arity
      emit ", vec!["
      for (i, arg) in args.toList.enum do
        if i > 0 then emit ", "
        emitArg arg
      emit "])"
  | Expr.reset _n x =>
      -- Reset: assert unique ownership
      -- In Rust, this is modeled as establishing mutable binding
      emit "{"
      emitLn ""
      emitIndent (indent + 1)
      emit "let mut "
      emit x
      emit " = "
      emit x
      emit ";"
      emitLn ""
      emitIndent (indent + 1)
      emit x
      emitLn ""
      emitIndent indent
      emit "}"
  | Expr.reuse x cidx _u ys =>
      -- In-place update: destructively update x to be a new constructor
      emit "{"
      emitLn ""
      emitIndent (indent + 1)
      emit x
      emit " = "
      emit x
      emit ".reuse("
      emit cidx.2  -- ctor_idx
      emit ", vec!["
      for (i, y) in ys.toList.enum do
        if i > 0 then emit ", "
        emitArg y
      emit "]);"
      emitLn ""
      emitIndent indent
      emit "}"
  | Expr.box x =>
      -- Box a scalar value: wrap it in LeanValue
      emit "LeanValue::from("
      emit x
      emit ")"
  | Expr.unbox x =>
      -- Unbox: extract scalar from LeanValue
      emit x
      emit ".as_int().expect(\"unbox: not an integer\")"
  | _ =>
      throw "unsupported expression type"

/-- Generate Rust code for literal values -/
and emitLit (lit : LitValue) : M Unit := do
  match lit with
  | LitValue.nat n =>
      emit "LeanValue::Nat(BigUint::from("
      emit n
      emit "u32))"
  | LitValue.int i =>
      emit "LeanValue::Int("
      emit i
      emit ")"
  | LitValue.string s =>
      emit "LeanValue::String(\""
      emit s
      emit "\".to_string())"
  | LitValue.float f =>
      emit "LeanValue::Float("
      emit f
      emit ")"
  | _ =>
      throw "unsupported literal type"

/-- Generate Rust code for a function body -/
def emitFnBody (indent : Nat) (body : FnBody) : M Unit := do
  match body with
  | FnBody.var x =>
      emit s!"{x}"
  | FnBody.let x e body =>
      emitIndent indent
      emit "let "
      emit x
      emit " = "
      emitExpr (indent + 1) e
      emitLn ";"
      emitFnBody indent body
  | FnBody.ret x =>
      emitIndent indent
      emit "return "
      emit x
      emitLn ";"
  | FnBody.unreachable =>
      emitIndent indent
      emitLn "unreachable!()"
  | FnBody.case x cases =>
      emitIndent indent
      emit "match "
      emit x
      emitLn " {"
      for (idx, case) in cases.toList.enum do
        emitIndent (indent + 1)
        emit (s!"{idx} => {{")
        emitLn ""
        emitFnBody (indent + 2) case
        emitIndent (indent + 1)
        emitLn "}"
      emitIndent indent
      emitLn "}"
  | FnBody.jmp label args =>
      -- Jump to a join point
      -- For now, model as a loop or recursive call
      emitIndent indent
      emit "// JMP to join point "
      emit label
      emitLn ""
      emitIndent indent
      emit "return "
      if args.isEmpty then
        emit "LeanValue::Unit"
      else
        emit (argToRustExpr args[0]!)
      emitLn ";"
  | FnBody.contThenElse cond cont1 cont2 args =>
      -- Conditional: if cond is true, execute cont1, else cont2
      emitIndent indent
      emit "if "
      emit cond
      emitLn " {"
      emitFnBody (indent + 1) cont1
      emitIndent indent
      emitLn "} else {"
      emitFnBody (indent + 1) cont2
      emitIndent indent
      emitLn "}"
  | _ =>
      throw "unsupported function body type"

-- ============================================================================
-- Function Declaration Emission
-- ============================================================================

/-- Generate function signature for a Lean IR function -/
def emitFnSignature (decl : Decl) : M Unit := do
  let name ← toRustName decl.name
  emit "pub fn "
  emit name
  emit "("

  -- Emit parameters
  let params := decl.params
  for (i, param) in params.toList.enum do
    if i > 0 then emit ", "
    emit param.name
    emit ": "
    -- For now, assume all heap-allocated objects are LeanValue
    match param.ty with
    | IRType.object | IRType.tagged | IRType.tobject | IRType.erased =>
        if param.borrow then
          emit "&LeanValue"
        else
          emit "LeanValue"
    | _ => emit (toRustType param.ty)

  emit ") -> "
  match decl.resultType with
  | IRType.object | IRType.tagged | IRType.tobject | IRType.erased =>
      emit "LeanValue"
  | _ => emit (toRustType decl.resultType)

/-- Emit a complete function declaration -/
def emitFnDecl (decl : Decl) : M Unit := do
  emitFnSignature decl
  emitLn " {"
  match decl.body with
  | .fun funBody =>
      emitFnBody 1 funBody
  | _ =>
      emitLn "  // TODO: implement non-function declarations"
  emitLn "}"
  emitLn ""

-- ============================================================================
-- Module-Level Code Generation
-- ============================================================================

/-- Generate the Rust prelude with imports and configuration -/
def emitPrelude : M Unit := do
  let modName ← getModName
  emitLn "// Autogenerated Rust code by Lean IR EmitRust backend"
  emitLn "// This file should not be edited manually."
  emitLn ""
  emitLn "use lean_runtime::LeanValue;"
  emitLn "use num_bigint::BigUint;"
  emitLn ""
  emitLn s!"// Module: {modName}"
  emitLn ""

/-- Emit the main entry point (if applicable) -/
def emitMainFn : M Unit := do
  emitLn "#[no_mangle]"
  emitLn "pub extern \"C\" fn lean_main() -> i32 {"
  emitLn "  // TODO: Implement main entry point"
  emitLn "  0"
  emitLn "}"
  emitLn ""

/-- Generate Rust code for all declarations in a module -/
def emitDecls (decls : Array Decl) : M Unit := do
  for decl in decls do
    try
      match decl.kind with
      | DeclKind.fun =>
          emitFnDecl decl
      | DeclKind.extern =>
          -- TODO: Implement extern declarations
          emitLn s!"// extern {decl.name}: not yet implemented"
      | DeclKind.constant =>
          -- TODO: Implement constant declarations
          emitLn s!"// const {decl.name}: not yet implemented"
      | _ =>
          emitLn s!"// {decl.name}: unsupported declaration type"
    catch e =>
      emitLn s!"// Error processing {decl.name}: {e.toString}"

-- ============================================================================
-- Main Code Generation Entry Point
-- ============================================================================

/-- Generate complete Rust code for an array of IR declarations -/
def emitRust (decls : Array Decl) : M String := do
  emitPrelude
  emitDecls decls
  emitMainFn
  get

/-- Run the code generator and produce Rust source code -/
def runEmitRust (env : Environment) (modName : Name) (decls : Array Decl) :
    Except String String := do
  let ctx : Context := {
    env := env
    modName := modName
  }
  let (code, _) ← (emitRust decls).run ctx "" |>.run ""
  return code

-- ============================================================================
-- Integration with Lean Compiler Pipeline
-- ============================================================================

/-- Main entry point for the Rust code generator -/
def generateRust (env : Environment) (modName : Name) (decls : Array Decl) :
    IO String := do
  match runEmitRust env modName decls with
  | .error msg => throw (IO.userError msg)
  | .ok code => pure code

-- ============================================================================
-- JSON IR Export for lean-codegen Integration
-- ============================================================================

/-- Convert IRType to JSON string -/
def irTypeToJson : IRType → String
  | IRType.float      => "{ \"type\": \"float\" }"
  | IRType.float32    => "{ \"type\": \"float\" }"
  | IRType.uint8      => "{ \"type\": \"uint8\" }"
  | IRType.uint16     => "{ \"type\": \"uint16\" }"
  | IRType.uint32     => "{ \"type\": \"uint32\" }"
  | IRType.uint64     => "{ \"type\": \"uint64\" }"
  | IRType.usize      => "{ \"type\": \"usize\" }"
  | IRType.object     => "{ \"type\": \"object\" }"
  | IRType.tagged     => "{ \"type\": \"object\" }"
  | IRType.tobject    => "{ \"type\": \"object\" }"
  | IRType.erased     => "{ \"type\": \"irrelevant\" }"
  | _                 => "{ \"type\": \"object\" }"

/-- Convert LitValue to JSON string -/
def litValueToJson : LitValue → String
  | LitValue.nat n    => s!"{{ \"type\": \"nat\", \"value\": \"{n}\" }}"
  | LitValue.int i    => s!"{{ \"type\": \"int\", \"value\": {i} }}"
  | LitValue.string s => s!"{{ \"type\": \"str\", \"value\": \"{s}\" }}"
  | LitValue.float f  => s!"{{ \"type\": \"nat\", \"value\": \"{f}\" }}"
  | _                 => "{ \"type\": \"nat\", \"value\": \"0\" }"

/-- Convert Arg to JSON string -/
def argToJson : Arg → String
  | .var x   => s!"\"{x}\""
  | .erased  => "\"_erased\""

/-- Convert Expr to JSON string -/
partial def exprToJson (e : Expr) : String :=
  match e with
  | Expr.var x =>
      s!"{{ \"type\": \"var\", \"name\": \"{x}\" }}"
  | Expr.lit v =>
      s!"{{ \"type\": \"lit\", \"value\": {litValueToJson v} }}"
  | Expr.ctor cidx args =>
      let argsJson := String.intercalate ", " (args.toList.map argToJson)
      s!"{{ \"type\": \"ctor\", \"ctor_idx\": {cidx.2}, \"fields\": [{argsJson}] }}"
  | Expr.proj _cidx fieldIdx x =>
      s!"{{ \"type\": \"proj\", \"ctor_idx\": 0, \"field_idx\": {fieldIdx}, \"var\": \"{x}\" }}"
  | Expr.app f args =>
      let argsJson := String.intercalate ", " (args.toList.map argToJson)
      s!"{{ \"type\": \"app\", \"func\": \"{f}\", \"args\": [{argsJson}] }}"
  | Expr.pap f args =>
      let argsJson := String.intercalate ", " (args.toList.map argToJson)
      s!"{{ \"type\": \"pap\", \"func\": \"{f}\", \"args\": [{argsJson}] }}"
  | Expr.reset n x =>
      s!"{{ \"type\": \"reset\", \"count\": {n}, \"var\": \"{x}\" }}"
  | Expr.reuse x cidx _u ys =>
      let fieldsJson := String.intercalate ", " (ys.toList.map argToJson)
      s!"{{ \"type\": \"reuse\", \"var\": \"{x}\", \"ctor_idx\": {cidx.2}, \"update_count\": 0, \"fields\": [{fieldsJson}] }}"
  | Expr.box x =>
      s!"{{ \"type\": \"box\", \"var\": \"{x}\" }}"
  | Expr.unbox x =>
      s!"{{ \"type\": \"unbox\", \"var\": \"{x}\" }}"
  | _ =>
      "{ \"type\": \"lit\", \"value\": { \"type\": \"nat\", \"value\": \"0\" } }"

/-- Convert FnBody to JSON string -/
partial def fnBodyToJson (body : FnBody) : String :=
  match body with
  | FnBody.var x =>
      s!"{{ \"type\": \"ret\", \"var\": \"{x}\" }}"
  | FnBody.let x e bodyNext =>
      s!"{{ \"type\": \"let\", \"var\": \"{x}\", \"expr\": {exprToJson e}, \"body\": {fnBodyToJson bodyNext} }}"
  | FnBody.ret x =>
      s!"{{ \"type\": \"ret\", \"var\": \"{x}\" }}"
  | FnBody.unreachable =>
      "{ \"type\": \"ret\", \"var\": \"_unit\" }"
  | FnBody.case x cases =>
      let casesJson := String.intercalate ", " (cases.toList.map fnBodyToJson)
      s!"{{ \"type\": \"case\", \"scrutinee\": \"{x}\", \"cases\": [{casesJson}] }}"
  | FnBody.jmp label args =>
      let argsJson := String.intercalate ", " (args.toList.map argToJson)
      s!"{{ \"type\": \"jmp\", \"label\": \"{label}\", \"args\": [{argsJson}] }}"
  | _ =>
      "{ \"type\": \"ret\", \"var\": \"_unit\" }"

/-- Convert Param to JSON string -/
def paramToJson (p : Param) : M String := do
  pure s!"{{ \"name\": \"{p.name}\", \"param_type\": {irTypeToJson p.ty}, \"borrowed\": {p.borrow} }}"

/-- Convert Decl to JSON string -/
def declToJson (decl : Decl) : M String := do
  match decl.body with
  | .fun funBody =>
      let name ← toRustName decl.name
      let paramsJson ← (decl.params.toList.map paramToJson).mapM id
      let paramsStr := String.intercalate ", " paramsJson
      let bodyJson := fnBodyToJson funBody
      let retTypeJson := irTypeToJson decl.resultType
      pure s!"{{ \"type\": \"fn\", \"name\": \"{name}\", \"params\": [{paramsStr}], \"return_type\": {retTypeJson}, \"body\": {bodyJson} }}"
  | _ =>
      pure "{ \"type\": \"extern\", \"name\": \"unknown\", \"params\": [], \"return_type\": { \"type\": \"object\" } }"

/-- Generate complete JSON IR for all declarations -/
def emitJsonIR (decls : Array Decl) : M String := do
  let modName ← getModName
  let declsJson ← (decls.toList.map declToJson).mapM id
  let declsStr := String.intercalate ", " declsJson
  pure s!"{{
  \"module_name\": \"{modName}\",
  \"imports\": [],
  \"declarations\": [{declsStr}]
}}"

/-- Run the JSON IR generator and produce JSON string -/
def runEmitJsonIR (env : Environment) (modName : Name) (decls : Array Decl) :
    Except String String := do
  let ctx : Context := {
    env := env
    modName := modName
  }
  let (json, _) ← (emitJsonIR decls).run ctx "" |>.run ""
  return json

/-- Main entry point for JSON IR export -/
def generateJsonIR (env : Environment) (modName : Name) (decls : Array Decl) :
    IO String := do
  match runEmitJsonIR env modName decls with
  | .error msg => throw (IO.userError msg)
  | .ok json => pure json

/-- Emit JSON IR for all declarations in the environment -/
def emitJsonIR (env : Environment) (modName : Name) : IO String := do
  let decls := CompilerM.getDecls env |>.toArray
  generateJsonIR env modName decls

end Lean.IR.EmitRust

end
