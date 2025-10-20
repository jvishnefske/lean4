/- Simple arithmetic example for Rust backend testing -/

-- Basic arithmetic function
def add_one (n : Nat) : Nat :=
  n + 1

-- More complex function with pattern matching
def factorial : Nat → Nat
  | 0 => 1
  | n + 1 => (n + 1) * factorial n

-- Function returning true
def always_true : Bool :=
  true

-- String manipulation
def greet (name : String) : String :=
  "Hello, " ++ name ++ "!"

-- Test evaluation
#eval add_one 5      -- Expected: 6
#eval factorial 5    -- Expected: 120
#eval always_true    -- Expected: true
#eval greet "World"  -- Expected: "Hello, World!"
