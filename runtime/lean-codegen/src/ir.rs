//! Lean IR data structures
//!
//! This module defines Rust representations of Lean's Intermediate Representation (IR)
//! that can be serialized from Lean's EmitRust backend.

use serde::{Deserialize, Serialize};

/// Complete Lean IR for a module
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeanIR {
    pub module_name: String,
    pub declarations: Vec<IRDecl>,
    pub imports: Vec<String>,
}

/// Top-level declaration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum IRDecl {
    #[serde(rename = "fn")]
    Function {
        name: String,
        params: Vec<IRParam>,
        return_type: IRType,
        body: IRFnBody,
    },

    #[serde(rename = "extern")]
    External {
        name: String,
        params: Vec<IRParam>,
        return_type: IRType,
    },

    #[serde(rename = "const")]
    Constant {
        name: String,
        value_type: IRType,
        value: IRExpr,
    },
}

/// Function parameter
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IRParam {
    pub name: String,
    pub param_type: IRType,
    pub borrowed: bool,
}

/// IR type system
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum IRType {
    #[serde(rename = "object")]
    Object,

    // Unsigned integers
    #[serde(rename = "uint8")]
    UInt8,

    #[serde(rename = "uint16")]
    UInt16,

    #[serde(rename = "uint32")]
    UInt32,

    #[serde(rename = "uint64")]
    UInt64,

    #[serde(rename = "usize")]
    USize,

    // Signed integers
    #[serde(rename = "int8")]
    Int8,

    #[serde(rename = "int16")]
    Int16,

    #[serde(rename = "int32")]
    Int32,

    #[serde(rename = "int64")]
    Int64,

    #[serde(rename = "isize")]
    ISize,

    // Floating point
    #[serde(rename = "float")]
    Float,

    #[serde(rename = "float32")]
    Float32,

    #[serde(rename = "float64")]
    Float64,

    #[serde(rename = "irrelevant")]
    Irrelevant,
}

/// Function body (control flow)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum IRFnBody {
    #[serde(rename = "let")]
    Let {
        var: String,
        expr: Box<IRExpr>,
        body: Box<IRFnBody>,
    },

    #[serde(rename = "ret")]
    Return {
        var: String,
    },

    #[serde(rename = "case")]
    Case {
        scrutinee: String,
        cases: Vec<IRFnBody>,
    },

    #[serde(rename = "jmp")]
    Jump {
        label: String,
        args: Vec<String>,
    },
}

/// IR expressions (value computation)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum IRExpr {
    #[serde(rename = "ctor")]
    Constructor {
        ctor_idx: u32,
        fields: Vec<String>,
    },

    #[serde(rename = "proj")]
    Projection {
        ctor_idx: u32,
        field_idx: u32,
        var: String,
    },

    #[serde(rename = "app")]
    Application {
        func: String,
        args: Vec<String>,
    },

    #[serde(rename = "pap")]
    PartialApplication {
        func: String,
        args: Vec<String>,
    },

    #[serde(rename = "reset")]
    Reset {
        count: u32,
        var: String,
    },

    #[serde(rename = "reuse")]
    Reuse {
        var: String,
        ctor_idx: u32,
        update_count: u32,
        fields: Vec<String>,
    },

    #[serde(rename = "lit")]
    Literal {
        value: LitValue,
    },

    #[serde(rename = "box")]
    Box {
        var: String,
    },

    #[serde(rename = "unbox")]
    Unbox {
        var: String,
    },
}

/// Literal values
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum LitValue {
    #[serde(rename = "nat")]
    Nat { value: String },

    #[serde(rename = "str")]
    String { value: String },

    #[serde(rename = "bool")]
    Bool { value: bool },

    #[serde(rename = "int")]
    Int { value: i64 },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ir_serialization() {
        let ir = LeanIR {
            module_name: "Test".to_string(),
            declarations: vec![],
            imports: vec!["Lean.Data.Nat".to_string()],
        };

        let json = serde_json::to_string(&ir).unwrap();
        let deserialized: LeanIR = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.module_name, "Test");
        assert_eq!(deserialized.imports.len(), 1);
    }

    #[test]
    fn test_expr_serialization() {
        let expr = IRExpr::Literal {
            value: LitValue::Nat {
                value: "42".to_string(),
            },
        };

        let json = serde_json::to_string(&expr).unwrap();
        assert!(json.contains("\"type\":\"lit\""));
    }
}
