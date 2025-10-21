//! Example showing how to use RustFormatter in a code generation pipeline
//!
//! This demonstrates a realistic scenario where you're generating Rust code
//! programmatically and want to ensure it's properly formatted.

use lean_codegen::formatter::RustFormatter;

/// A simple code generator that builds Rust code programmatically
struct SimpleCodeGen {
    formatter: RustFormatter,
    code: String,
}

impl SimpleCodeGen {
    fn new() -> Self {
        Self {
            formatter: RustFormatter::new(4, 100),
            code: String::new(),
        }
    }

    /// Generate a struct definition
    fn add_struct(&mut self, name: &str, fields: &[(&str, &str)]) {
        self.code.push_str(&format!("struct {name}{{"));
        for (field_name, field_type) in fields {
            self.code.push_str(&format!("{field_name}:{field_type},"));
        }
        self.code.push_str("}");
    }

    /// Generate an impl block with a constructor
    fn add_constructor(&mut self, struct_name: &str, fields: &[(&str, &str)]) {
        self.code.push_str(&format!("impl {struct_name}{{"));
        self.code.push_str("pub fn new(");

        // Add parameters
        for (i, (field_name, field_type)) in fields.iter().enumerate() {
            if i > 0 {
                self.code.push(',');
            }
            self.code.push_str(&format!("{field_name}:{field_type}"));
        }

        self.code.push_str(")->Self{Self{");

        // Add field initializers
        for (i, (field_name, _)) in fields.iter().enumerate() {
            if i > 0 {
                self.code.push(',');
            }
            self.code.push_str(field_name);
        }

        self.code.push_str("}}}}");
    }

    /// Generate a method
    fn add_method(&mut self, _struct_name: &str, method_name: &str, body: &str) {
        // Find the last } and insert before it
        if let Some(pos) = self.code.rfind('}') {
            let insert = format!("pub fn {method_name}(&self){{{body}}}");
            self.code.insert_str(pos, &insert);
        }
    }

    /// Format and return the generated code
    fn finalize(self) -> String {
        self.formatter.format(&self.code)
    }
}

fn main() {
    println!("=== Example: Code Generation with Automatic Formatting ===\n");

    // Example 1: Generate a Point struct
    {
        let mut gen = SimpleCodeGen::new();

        gen.add_struct("Point", &[("x", "i32"), ("y", "i32")]);
        gen.add_constructor("Point", &[("x", "i32"), ("y", "i32")]);
        gen.add_method("Point", "magnitude",
            "((self.x*self.x+self.y*self.y)as f64).sqrt()");

        let formatted = gen.finalize();
        println!("Generated Point struct:\n{}\n", formatted);
    }

    // Example 2: Generate a Color enum with methods
    {
        let mut code = String::new();

        // Generate enum
        code.push_str("enum Color{Red,Green,Blue,Custom(u8,u8,u8)}");
        code.push_str("impl Color{");
        code.push_str("pub fn to_hex(&self)->String{");
        code.push_str("match self{");
        code.push_str("Color::Red=>\"#FF0000\".to_string(),");
        code.push_str("Color::Green=>\"#00FF00\".to_string(),");
        code.push_str("Color::Blue=>\"#0000FF\".to_string(),");
        code.push_str("Color::Custom(r,g,b)=>format!(\"#{:02X}{:02X}{:02X}\",r,g,b),");
        code.push_str("}}}");

        let formatter = RustFormatter::new(4, 100);
        let formatted = formatter.format(&code);
        println!("Generated Color enum:\n{}\n", formatted);
    }

    // Example 3: Generate a trait and implementation
    {
        let mut code = String::new();

        code.push_str("trait Drawable{fn draw(&self)->String;}");
        code.push_str("struct Circle{radius:f64}");
        code.push_str("impl Drawable for Circle{");
        code.push_str("fn draw(&self)->String{");
        code.push_str("format!(\"Circle with radius {}\",self.radius)");
        code.push_str("}}");

        let formatter = RustFormatter::new(4, 100);
        let formatted = formatter.format(&code);
        println!("Generated trait and implementation:\n{}\n", formatted);
    }

    // Example 4: Generate multiple functions
    {
        let mut code = String::new();

        code.push_str("pub fn add(a:i32,b:i32)->i32{a+b}");
        code.push_str("pub fn sub(a:i32,b:i32)->i32{a-b}");
        code.push_str("pub fn mul(a:i32,b:i32)->i32{a*b}");
        code.push_str("pub fn div(a:i32,b:i32)->Option<i32>{");
        code.push_str("if b==0{None}else{Some(a/b)}");
        code.push_str("}");

        let formatter = RustFormatter::new(4, 100);
        let formatted = formatter.format(&code);
        println!("Generated math functions:\n{}\n", formatted);
    }

    println!("=== All code has been automatically formatted! ===");
}
