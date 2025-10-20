# Architectural Specification: Lean 4 Safe Rust-Only Backend

## Overview

This document specifies the minimum necessary development to integrate a safe Rust code generation backend into Lean 4, with a pure Rust runtime requiring **no Foreign Function Interface (FFI)** and no C dependencies for generated code. The architecture leverages the existing Lean 4 C-based binary for initial bootstrapping only, then transitions to generating idiomatic Rust code that executes against a self-contained, Rust-native runtime.

---

## I. Foundational Architecture: Bootstrapping Strategy and Compiler Phases

### I.A. The Two-Stage Bootstrap Process

The development strategy employs a two-stage bootstrap:

**Stage 1 (Bootstrapping):** The existing Lean 4 binary, compiled from C, serves solely as the host compiler. Its role is to compile the Lean 4 compiler code (written in Lean) that generates the Rust backend. This stage is executed once and represents the traditional Lean 4 infrastructure—it is **not** modified or extended.

**Stage 2 (Rust Generation):** A modified Lean 4 compiler (compiled by Stage 1) generates Rust code and compiles it against the pure Rust runtime library. The output is fully Rust-based, requiring no C runtime, FFI bindings, or external dependencies beyond standard Rust tooling.

**Subsequent Stages:** Once the Rust-based Lean compiler is functional and sufficiently performant, it can recursively compile itself, eliminating dependency on the C-based bootstrap binary.

This staged approach provides:
- **Minimal disruption:** The existing C ecosystem remains untouched
- **Gradual transition:** The Rust backend can be developed, tested, and optimized incrementally
- **Clean separation:** No FFI boundary pollution in the generated code

### I.B. Lean 4 Compiler Pipeline (Unchanged Front-End)

The Lean compilation pipeline remains entirely unchanged through the elaboration phase:

1. **Parsing:** Source code → Syntax objects
2. **Macro Expansion:** Syntactic sugar → Core syntax
3. **Elaboration:** Syntax → Expr (core type theory representation)
4. **Kernel Checking:** Verification of Expr against type theory rules
5. **Proof Erasure:** Removal of proof terms, retention of computational content
6. **IR Generation:** Expr → Intermediate Representation (IR) structures

The modification point occurs **after** IR generation, where the existing EmitC module is extended with a parallel EmitRust module. Both can coexist, allowing side-by-side compilation targets.

### I.C. The Lean Intermediate Representation (IR) as a Compilation Target

The Lean IR, defined in `Lean.Compiler.IR`, is an imperative, first-order intermediate representation optimized for reference-counted memory management. Its data structures are:

- **Decl:** Top-level declarations (functions, constructors, constants)
- **FnBody:** Function bodies, representing control flow and sequencing
- **Expr:** Value expressions that compute results for binding within FnBody

The IR is deliberately independent of any specific backend implementation language. This permits multiple backends—C, Rust, JavaScript, etc.—to be built without modifying the front-end or IR generation.

---

## II. The Lean Intermediate Representation: Semantics and Translation Challenges

### II.A. Core IR Constructs

The IR employs the following primary constructs:

#### FnBody (Function Body / Control Flow)

```lean
inductive FnBody where
  | let (x : VarId) (e : Expr) (f : FnBody)    -- Local binding
  | ret (x : VarId)                             -- Return value
  | case (x : VarId) (cases : Array (FnBody))   -- Pattern match
  | jmp (j : JoinPointId) (xs : Array VarId)   -- Jump to join point
```

#### Expr (Value Computation)

```lean
inductive Expr where
  | ctor (cidx : CtorIdx) (fields : Array VarId)          -- Constructor allocation
  | proj (cidx : CtorIdx) (fieldIdx : UInt) (x : VarId)   -- Field projection
  | app (f : VarId) (args : Array VarId)                  -- Function call
  | pap (f : VarId) (args : Array VarId)                  -- Partial application
  | reset (n : UInt) (x : VarId)                          -- Unique ownership assertion
  | reuse (x : VarId) (cidx : CtorIdx) (u : UInt) (fields : Array VarId) -- In-place update
  | lit (v : LitValue)                                     -- Literal value
  | box (x : VarId)                                        -- Box scalar value
  | unbox (x : VarId)                                      -- Unbox scalar value
```

### II.B. Ownership Model: From C RC to Rust Ownership

The critical architectural decision is how to translate Lean's explicit reference counting semantics into Rust's implicit ownership model.

#### Lean's RC Model (C Backend)
- Every heap-allocated value carries a reference count
- `lean_inc` increments the count; `lean_dec` decrements it
- When count reaches zero, memory is automatically freed
- Function parameters are either:
  - **Owned (lean_obj_arg):** Callee assumes ownership; must eventually `lean_dec` if not returned
  - **Borrowed (b_lean_obj_arg):** Caller retains ownership; callee must not modify or consume

#### Rust's Ownership Model (Native Approach)
- Each value has a unique owner; ownership can be transferred but not shared (by default)
- `Clone` implements shared ownership patterns (e.g., `Rc`, `Arc`)
- `Drop` automatically runs cleanup code when an owner goes out of scope
- References (`&T`) provide temporary, non-owning access

**Translation Strategy:** Map Lean owned parameters to Rust-owned values, and Lean borrowed parameters to Rust references. The key insight is that Rust's move semantics and automatic Drop align naturally with Lean's ownership transfer, without requiring explicit manual RC bookkeeping.

### II.C. Scalar vs. Heap-Allocated Values

The IR distinguishes between:

- **Heap-allocated objects:** Lean data constructors, closures, and other complex structures that require memory management
- **Scalar/boxed primitives:** Bool, Int, small tags that fit in a machine word

Scalar values in Lean are often represented as immediates (e.g., `Bool` as `uint8_t` 0 or 1) and do not participate in RC management. In the Rust backend, these map directly to Rust primitives (`bool`, `i64`, `u32`) or wrapper types where necessary.

### II.D. The Reset/Reuse Pattern: In-Place Updates in Functional Code

The most complex aspect of the IR translation is the `reset` and `reuse` instructions, which implement Lean's "functional but in-place" optimization:

- **`reset n x`:** Asserts that `x` is uniquely owned (refcount == 1) and safe for destructive mutation
- **`reuse x cidx u ys`:** Overwrites the memory of `x` with a new constructor of type `cidx` with fields `ys`, bypassing allocation

In Rust, this pattern is naturally expressed using **mutable references** and **move semantics**:

1. A value is moved (not copied) into a binding where it will be mutated
2. Rust's borrow checker statically guarantees that the value is uniquely owned
3. The mutation occurs in-place without explicit RC checks at runtime

This is a key architectural advantage of Rust over C: Rust's type system directly encodes the uniqueness guarantees that Lean expresses through runtime `reset` checks.

---

## III. Pure Rust Runtime Design: Replacing the C Dependency

### III.A. Architecture of the Lean Runtime Library (Pure Rust)

Instead of an FFI layer that wraps C code, we develop a complete, self-contained Rust runtime crate. This crate provides:

1. **Object Representation:** In-memory layout and allocation strategies for Lean objects
2. **Constructor API:** Functions to allocate and initialize constructors
3. **Field Access API:** Safe projection and mutation of object fields
4. **Primitive Operations:** Implementations of Nat, Array, String, and other built-in types
5. **Task/Concurrency Support:** Schedulers and multithreading primitives
6. **Garbage Collection / Memory Management:** Strategy for reclaiming unused objects

### III.B. Object Representation in Rust

Each Lean heap-allocated value is represented as a Rust struct:

```rust
// Core object header (metadata)
pub struct LeanObjectHeader {
    type_info: *const TypeInfo,   // Points to type descriptor
    ref_count: AtomicUsize,       // For cycle detection or debugging (see III.C)
}

// Concrete object variant (example: constructor object)
pub struct LeanObject {
    header: LeanObjectHeader,
    ctor_idx: u32,
    arity: u32,
    fields: Vec<Box<dyn Any>>,    // Heap-allocated fields (to be refined)
}
```

However, in practice, the object representation should be optimized for:
- **Tagged unions (enums):** Different constructor types may have different field layouts; use Rust `enum` for variant handling
- **Array-like storage:** Fixed-size field arrays to avoid the overhead of `Vec` for known constructor arities
- **Inline fields:** Scalar fields stored directly in the object, not heap-allocated

A more refined representation:

```rust
// Simplified: A generic object that can hold any constructor
pub enum LeanValue {
    Constructor {
        ctor_idx: u32,
        fields: Box<[LeanValue]>,  // Fixed array of fields
    },
    Closure {
        fn_ptr: fn_ptr,
        arity: usize,
        captured_args: Box<[LeanValue]>,
    },
    Array(Box<[LeanValue]>),
    String(String),
    Int(i64),
    Nat(BigUint),  // Arbitrary precision
    // ... other built-in types
}
```

### III.C. Memory Management Strategy

Rather than explicitly mimicking Lean's reference counting at the Rust level, the pure Rust runtime leverages Rust's native ownership model:

#### Option 1: Stack-Based Allocation with Rust Ownership (Recommended)

For most use cases, Lean objects are allocated on the heap using standard Rust allocators (`Box`, `Vec`). Ownership follows Rust's move semantics:

- When a variable binding goes out of scope, its `Drop` implementation automatically deallocates the object
- Shared ownership is handled via `Rc<T>` (single-threaded) or `Arc<T>` (multi-threaded)
- No reference counting bookkeeping is needed in generated code; the Rust compiler handles it transparently

This approach is **idiomatic Rust** and leverages decades of language design for memory safety.

#### Option 2: Garbage Collector (GC-Based)

For more complex patterns or where the generated code's ownership structure doesn't map neatly to Rust's borrow checker, a garbage collector can be introduced:

- A generational GC (e.g., based on arena allocation or copy-on-write)
- Rust code allocates objects from the GC heap without explicit ownership transfer
- The GC periodically traces reachable objects and frees unreachable ones
- This trades throughput for reduced allocation overhead and simpler generated code

A hybrid approach is recommended: use Rust's native ownership for simple, acyclic data structures, and a lightweight GC for complex graphs.

#### Option 3: Reference Counting with Cycle Detection (Lean-Compatible)

If necessary for compatibility with existing Lean semantics, a Rust-native reference counting system can be built:

```rust
pub struct Rc<T> {
    ptr: NonNull<RcBox<T>>,
}

struct RcBox<T> {
    rc: AtomicUsize,
    data: T,
}

impl<T> Clone for Rc<T> {
    fn clone(&self) -> Self {
        unsafe { (*self.ptr.as_ptr()).rc.fetch_add(1, Ordering::Relaxed); }
        Rc { ptr: self.ptr }
    }
}

impl<T> Drop for Rc<T> {
    fn drop(&mut self) {
        unsafe {
            if (*self.ptr.as_ptr()).rc.fetch_sub(1, Ordering::Release) == 1 {
                drop(Box::from_raw(self.ptr.as_ptr()));
            }
        }
    }
}
```

This is isomorphic to Lean's C RC but expressed idiomatically in Rust, with proper use of atomics for thread safety.

**Recommendation:** Start with **Option 1** (Stack-based with Rust ownership), as it best exploits Rust's type system and is most efficient. Transition to **Option 3** only if profiling shows that the ownership structure of generated code would benefit from cycles.

### III.D. Constructors and Object Allocation

The runtime provides type-safe constructors:

```rust
impl LeanValue {
    /// Allocate a constructor object
    pub fn new_ctor(ctor_idx: u32, fields: Vec<LeanValue>) -> Self {
        LeanValue::Constructor {
            ctor_idx,
            fields: fields.into_boxed_slice(),
        }
    }

    /// Project a field from a constructor
    pub fn proj(&self, field_idx: usize) -> Option<&LeanValue> {
        match self {
            LeanValue::Constructor { fields, .. } => fields.get(field_idx),
            _ => None,
        }
    }

    /// In-place update (reuse pattern)
    pub fn reuse(mut self, ctor_idx: u32, fields: Vec<LeanValue>) -> Self {
        // Rust's move semantics ensure `self` is uniquely owned
        LeanValue::Constructor {
            ctor_idx,
            fields: fields.into_boxed_slice(),
        }
    }
}
```

### III.E. Primitive Operations: Nat, Array, String

Built-in types are implemented as idiomatic Rust types:

- **Nat:** `BigUint` from the `num-bigint` crate (or a custom unlimited-precision type)
- **Array:** `Vec<LeanValue>` or specialized types for homogeneous arrays
- **String:** Rust's native `String` type
- **Int:** `i64` or `BigInt` for arbitrary precision

Operations on these types are provided as methods or free functions:

```rust
pub fn nat_add(a: Nat, b: Nat) -> Nat {
    a + b
}

pub fn array_push(mut arr: Vec<LeanValue>, elem: LeanValue) -> Vec<LeanValue> {
    arr.push(elem);
    arr
}

pub fn string_append(mut s1: String, s2: String) -> String {
    s1.push_str(&s2);
    s1
}
```

### III.F. Concurrency and Tasks

The Lean runtime provides a task scheduling API for concurrent execution:

```rust
pub struct Task<T> {
    handle: std::thread::JoinHandle<T>,
}

pub fn spawn_task<F, T>(f: F) -> Task<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    Task {
        handle: std::thread::spawn(f),
    }
}

pub fn await_task<T>(task: Task<T>) -> T {
    task.handle.join().expect("Task panicked")
}
```

More sophisticated concurrency patterns (work-stealing, thread pools, async/await) can be layered on top as needed.

---

## IV. Rust Code Generator Backend (EmitRust Module)

### IV.A. Module Structure and Integration

A new Lean module `Lean.Compiler.IR.EmitRust` is created, parallel to the existing `Lean.Compiler.IR.EmitC`. This module:

1. Traverses the IR (array of `Decl` structures)
2. Generates Rust source code as a string
3. Outputs the generated code to a `.rs` file
4. Invokes the Rust compiler (`rustc`) to compile the generated code against the runtime library

The module is fully metaprogrammable in Lean, allowing users to extend or customize code generation if desired.

### IV.B. Function Signature Mapping

Each Lean function is translated to a Rust function with a compatible calling convention.

#### Owned Parameters (Consumed)

```lean
-- Lean IR
def my_func (x : ObjRef) : ObjRef := ...  -- x is owned

-- Generated Rust
pub fn my_func(x: LeanValue) -> LeanValue {
    // x is owned; Drop runs automatically at function exit
    // if x is not returned
    ...
}
```

#### Borrowed Parameters (Non-Consuming)

```lean
-- Lean IR
def my_func (x : &ObjRef) : ObjRef := ...  -- x is borrowed

-- Generated Rust
pub fn my_func(x: &LeanValue) -> LeanValue {
    // x is a reference; cannot be modified or consumed
    // automatically returns when function exits
    ...
}
```

### IV.C. Translation of Core IR Constructs

| Lean IR Construct | Semantics | Generated Rust Pattern | Notes |
|---|---|---|---|
| `Expr.ctor i ys` | Allocate constructor | `LeanValue::new_ctor(i, vec![y1, y2, ...])` | Idiomatic Rust allocation via `Box`/`Vec` |
| `Expr.proj i x` | Field access | `x.proj(i).expect("invalid field")` | Safe projection with bounds checking |
| `Expr.app f xs` | Function call | `f(x1, x2, ...)` or `runtime::f(x1, x2, ...)` | Direct function call; ownership moves as parameters |
| `Expr.reset n x` | Unique ownership | `let mut x = x;` | Rust's move semantics ensure uniqueness; `mut` enables reuse |
| `Expr.reuse x i ys` | In-place update | `x = LeanValue::new_ctor(i, vec![y1, ...]);` or `x.reuse(i, vec![...])` | Overwrites `x` in-place via reassignment |
| `FnBody.let x := e; F` | Local binding | `let x = e; ...` | Rust `let` binding; Drop runs at scope exit |
| `FnBody.ret x` | Return | `x` or `return x;` | Ownership transferred to caller; no Drop run on return |
| `FnBody.case x of [...]` | Pattern match | `match x { LeanValue::Constructor { ctor_idx, ... } => { ... } }` | Exhaustive match over constructor tag |
| `FnBody.jmp j xs` | Jump / recursion | Loop with labeled `break` or recursive call | Ownership and lifetimes must be carefully managed across jumps |

### IV.D. Generation of Rust Module Structure

The generated `.rs` file has the following structure:

```rust
// Autogenerated by Lean EmitRust backend

use lean_runtime::LeanValue;

// Forward declarations / type definitions
// (if necessary for recursive types)

// Generated function definitions
pub fn lean_func_1(arg1: LeanValue, arg2: LeanValue) -> LeanValue {
    // Implementation
}

pub fn lean_func_2(arg1: LeanValue) -> LeanValue {
    // Implementation
}

// ... more functions

// Main entry point (if compiling to executable)
#[no_mangle]
pub extern "C" fn lean_main() -> i64 {
    let result = lean_func_1(...);
    // Convert result to exit code or return value
    0
}
```

### IV.E. Control Flow and Ownership Across Jumps

The translation of `FnBody.jmp` (jump / join points) is non-trivial, as it must preserve ownership invariants:

#### Pattern 1: Local Loops

For simple recursion or iteration within a function, use a Rust loop:

```lean
-- Lean IR
FnBody.jmp loop_label [x, acc]

-- Generated Rust
'loop_label: loop {
    let (x, acc) = (x, acc);
    match ... {
        ...
        break 'loop_label;  // or continue with new values
    }
}
```

#### Pattern 2: Recursive Calls

For non-local jumps or mutual recursion, emit a direct recursive function call:

```rust
pub fn loop_helper(x: LeanValue, acc: LeanValue, depth: usize) -> LeanValue {
    if depth > MAX_DEPTH { panic!("Stack overflow"); }

    // Loop body
    match ... {
        ...
        loop_helper(new_x, new_acc, depth + 1)
    }
}
```

**Key consideration:** Ownership of values across jumps must be explicit. Variables that are referenced after a jump either must be moved into the jump or captured by reference. The Rust borrow checker will statically verify correctness.

### IV.F. Generating Idiomatic Rust with the `pretty` Crate

To generate human-readable Rust code, the EmitRust module uses a pretty-printing library (e.g., `prettytable`, `write!`, or a custom combinator), producing well-formatted source with proper indentation and comments.

---

## V. The Pure Rust Runtime Library: Comprehensive Specification

### V.A. Crate Structure

```
lean-runtime/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── object.rs        -- LeanValue enum and object representation
│   ├── alloc.rs         -- Memory allocation strategies
│   ├── primitives.rs    -- Nat, Array, String, etc.
│   ├── task.rs          -- Concurrency and tasks
│   └── gc.rs            -- (Optional) Garbage collector
```

### V.B. Object Representation (`object.rs`)

```rust
pub enum LeanValue {
    Constructor {
        type_id: u32,
        fields: Box<[LeanValue]>,
    },
    Closure {
        fn_id: u32,
        captured_args: Vec<LeanValue>,
    },
    Array(Vec<LeanValue>),
    String(String),
    Int(i64),
    Nat(BigUint),
    Bool(bool),
    Unit,
    // ... other built-in types
}

impl LeanValue {
    pub fn is_unit(&self) -> bool { matches!(self, LeanValue::Unit) }
    pub fn as_int(&self) -> Option<i64> { ... }
    pub fn as_string(&self) -> Option<&str> { ... }
    // ... accessor methods
}
```

### V.C. Allocation and Deallocation (`alloc.rs`)

Lean's IR generation already performs RC optimization, inserting `reset` and `reuse` instructions where beneficial. The Rust runtime can leverage this by:

1. **Providing allocation primitives** that the generated code calls
2. **Letting Rust's Drop trait handle deallocation** automatically
3. **Using arena allocators** for bulk allocation of temporary objects (if profiling indicates benefit)

```rust
pub fn allocate_ctor(type_id: u32, fields: Vec<LeanValue>) -> LeanValue {
    LeanValue::Constructor {
        type_id,
        fields: fields.into_boxed_slice(),
    }
}

// Arena allocator (optional for high-performance scenarios)
pub struct ArenaAllocator {
    arena: std::alloc::Global,
}

impl ArenaAllocator {
    pub fn allocate(&self, size: usize) -> *mut u8 {
        // Allocate from global heap for simplicity
        unsafe {
            std::alloc::GlobalAlloc::alloc(
                &std::alloc::Global,
                std::alloc::Layout::from_size_align(size, 8).unwrap(),
            )
        }
    }
}
```

### V.D. Primitive Operations (`primitives.rs`)

Implementations of arithmetic, string, and array operations:

```rust
pub fn nat_add(a: BigUint, b: BigUint) -> BigUint { a + b }
pub fn nat_mul(a: BigUint, b: BigUint) -> BigUint { a * b }
pub fn nat_div(a: BigUint, b: BigUint) -> Option<BigUint> {
    if b == 0.into() { None } else { Some(a / b) }
}

pub fn array_get(arr: &Vec<LeanValue>, idx: usize) -> Option<&LeanValue> {
    arr.get(idx)
}

pub fn array_set(mut arr: Vec<LeanValue>, idx: usize, val: LeanValue) -> Option<Vec<LeanValue>> {
    if idx < arr.len() {
        arr[idx] = val;
        Some(arr)
    } else {
        None
    }
}

pub fn string_length(s: &str) -> usize { s.len() }
pub fn string_append(mut s1: String, s2: &str) -> String {
    s1.push_str(s2);
    s1
}
```

### V.E. Task and Concurrency (`task.rs`)

```rust
pub fn spawn_task<F>(f: F) -> TaskHandle
where
    F: FnOnce() -> LeanValue + Send + 'static,
{
    let handle = std::thread::spawn(f);
    TaskHandle(handle)
}

pub struct TaskHandle(std::thread::JoinHandle<LeanValue>);

impl TaskHandle {
    pub fn join(self) -> LeanValue {
        self.0.join().expect("Task panicked")
    }
}
```

---

## VI. Code Generator Implementation: `EmitRust.lean`

### VI.A. Module Skeleton

```lean
namespace Lean.Compiler.IR

def emitRust (decls : Array Decl) : IO String := do
  let mut code := ""
  code := code ++ genHeader
  for decl in decls do
    code := code ++ (genDecl decl)
  code := code ++ genFooter
  return code

def genHeader : String :=
  "// Autogenerated Rust code by Lean EmitRust backend\n\n" ++
  "use lean_runtime::LeanValue;\n\n"

def genDecl (decl : Decl) : String :=
  match decl with
  | Decl.fn name fn_body => genFunction name fn_body
  | Decl.extern name _ => genExtern name

def genFunction (name : String) (fn_body : FnBody) : String := by
  -- Translate function body to Rust
  let params := getParams fn_body
  let body_code := genFnBody fn_body
  return s!"pub fn {name}({params}) -> LeanValue {{\n{body_code}\n}}\n"

def genFnBody : FnBody → String := fun
  | FnBody.let x e f => s!"let {x} = {genExpr e};\n{genFnBody f}"
  | FnBody.ret x => s!"return {x};"
  | FnBody.case x cases => genCase x cases

def genExpr : Expr → String := fun
  | Expr.ctor cidx ys => s!"LeanValue::new_ctor({cidx}, vec![{genList ys}])"
  | Expr.proj i x => s!"{x}.proj({i})"
  | Expr.app f xs => s!"{f}({genList xs})"
  | Expr.reset _ x => s!"let mut {x} = {x};"
  | Expr.reuse x cidx _ ys => s!"{x}.reuse({cidx}, vec![{genList ys}])"
  | _ => "unimplemented!()"

def genCase (x : VarId) (cases : Array FnBody) : String := by
  let cases_code := cases.mapIdx fun i body =>
    s!"{i} => {genFnBody body}"
  return s!"match {x} {{\n  {String.intercalate ",\n  " cases_code.toList}\n}}"

end Lean.Compiler.IR
```

### VI.B. Integration with Lean's Build System

The EmitRust module is registered as an alternative code generator in the Lean compiler's `Options`:

```lean
register_option compiler.rust : Bool := {
  descr := "Use Rust backend instead of C backend"
  defValue := false
}

-- In the compiler pipeline
if getBool `compiler.rust then
  IR.emitRust decls  -- Use Rust backend
else
  IR.emitC decls      -- Use C backend (default)
```

### VI.C. Build Process: From Lean to Rust to Binary

The complete toolchain:

1. **Lean Source** → (Lean compiler with C backend) → **C code** → (cc) → **Lean Bootstrap Binary**
2. **Lean Source** → (Lean Bootstrap Binary) → **Lean IR** → (EmitRust) → **Rust code** → (rustc) → **Rust Binary**
3. Optionally: **Rust Binary** (compiled Lean) → (Lean IR) → (EmitRust) → **Rust code** → (rustc) → **Final Rust Binary** (self-hosted)

---

## VII. Safety and Performance Characteristics

### VII.A. Safety Guarantees

The generated Rust code inherits the following safety properties:

1. **Memory Safety:** No buffer overflows, use-after-free, or double-free due to Rust's borrow checker
2. **Type Safety:** Type errors caught at compile time; no untagged unions or invalid casts
3. **Thread Safety:** Data races prevented by Rust's Send/Sync traits and the borrow checker
4. **Panic Safety:** Panics are explicit; the runtime can catch and handle them

However, safety is limited by:
- **Correctness of the Lean runtime library:** The runtime is trusted; bugs in the runtime can violate safety
- **Correctness of the EmitRust code generator:** Bugs in code generation can produce unsafe Rust (though the Rust compiler will likely catch this)
- **Trustworthiness of dependencies:** External crates (e.g., `num-bigint`) are treated as trusted

### VII.B. Performance Considerations

#### Potential Overheads

1. **Abstraction overhead:** Wrapping Lean objects in `LeanValue` enums adds indirection and tag checking
2. **Allocation overhead:** Rust's allocator may differ from Lean's C allocator; profiling is necessary
3. **Ownership transfers:** Move semantics require copying pointers; ideally inlined by LLVM

#### Optimization Opportunities

1. **Monomorphization:** Generate specialized functions for each concrete type used in the program
2. **Inlining:** The Rust compiler aggressively inlines small functions; this should recover much performance
3. **SIMD:** Use Rust's built-in SIMD capabilities for vectorizable operations
4. **Caching:** Cache results of expensive operations (e.g., field projections)

---

## VIII. Implementation Roadmap

### Phase 1: Foundation (2-3 weeks)

- [ ] Design and implement `LeanValue` enum and core object representation
- [ ] Implement basic primitive operations (Nat, Array, String)
- [ ] Write unit tests for object allocation and field access

### Phase 2: Code Generator (3-4 weeks)

- [ ] Implement `EmitRust.lean` module with basic IR translation
- [ ] Generate function signatures and simple expressions
- [ ] Integrate with Lean's compiler pipeline via options

### Phase 3: Control Flow and Advanced Constructs (2-3 weeks)

- [ ] Translate `reset` and `reuse` patterns
- [ ] Implement `case` and `jmp` translation
- [ ] Handle mutual recursion and tail calls

### Phase 4: Testing and Optimization (2-3 weeks)

- [ ] Write comprehensive test suite
- [ ] Profile generated code and identify bottlenecks
- [ ] Implement performance optimizations (inlining, monomorphization)
- [ ] Test self-hosting (Lean compiles itself to Rust)

### Phase 5: Refinement and Documentation (Ongoing)

- [ ] Complete runtime documentation
- [ ] Add examples and tutorials
- [ ] Benchmark against C backend

---

## IX. Conclusion

This architecture provides a clean, modular path to integrating a safe Rust code generation backend into Lean 4 without requiring FFI or external C dependencies in generated code. By leveraging Rust's native ownership model and the existing Lean IR infrastructure, the implementation is tractable and maintainable.

The key innovations are:

1. **Pure Rust runtime:** No FFI boundary; generated code is idiomatic Rust
2. **Rust ownership mapping:** Lean's ownership semantics map naturally to Rust's move semantics
3. **Staged bootstrap:** Existing C-based Lean binary bootstraps the Rust backend
4. **Minimal modification:** Only the code generator phase is extended; front-end unchanged

The primary development artifacts are:

- **`lean-runtime` crate:** Pure Rust standard library and runtime
- **`Lean.Compiler.IR.EmitRust` module:** IR-to-Rust code generator
- **Integration code:** Options, build system support

This approach positions Lean 4 for long-term sustainability and opens opportunities for eventual replacement of the C bootstrap with a self-hosted Rust implementation.

---

## Appendix: Comparison with C Backend

| Aspect | C Backend | Rust Backend |
|---|---|---|
| **Memory Management** | Manual RC (lean_inc/lean_dec) | Automatic via Drop/Clone |
| **Safety** | Unsafe by nature | Safe (enforced by compiler) |
| **FFI** | Implicit (targets C runtime) | None (targets Rust runtime) |
| **Dependencies** | C runtime library | Rust standard library + `num-bigint` |
| **Compilation Time** | Relatively fast | Potentially slower (LLVM backend) |
| **Generated Code Readability** | Lower (many manual RC calls) | Higher (idiomatic Rust) |
| **Bootstrap** | Already exists | Requires C-based initial bootstrap |
| **Performance** | Highly optimized | Depends on LLVM IR generation |

---

## Testing Framework and Workspace Integration

As of October 20, 2024, a comprehensive integration testing framework has been developed:

### Integration Testing Framework (`lean-integration-tests`)

**Location:** `runtime/lean-integration-tests/`

Provides:
- Complete test harness for validating EmitRust backend implementation
- LeanTestCase orchestrator for test lifecycle management
- LeanCompiler wrapper for invoking Lean with automatic PATH detection
- Code analysis utilities for verifying generated Rust code
- Error parsing and formatting utilities
- 6 unit tests + 8 integration tests (all passing)
- 2500+ lines of documentation across 5 comprehensive guides

### Workspace Configuration

**Location:** `./Cargo.toml` (repository root)

Unified workspace manages:
- Member crates: `lean-runtime`, `lean-integration-tests`
- Coordinated dependency management
- Shared build configuration
- Release profile optimization (LTO enabled)
- Cross-crate development support

### Running All Tests

From repository root:

```bash
cargo test --all  # 55+ tests passing
```

For detailed testing patterns, see: `runtime/lean-integration-tests/TESTING.md`

## References and Further Reading

- Lean 4 Documentation: https://lean-lang.org/
- Lean IR Specification: `Lean.Compiler.IR` module
- Rust Book (Ownership): https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html
- Perceus RC Algorithm: https://www.microsoft.com/en-us/research/publication/perceus/
- Integration Testing Guide: `runtime/lean-integration-tests/`
