/- Test constructors, pattern matching, and field access -/

inductive Color
  | red
  | green
  | blue

inductive Point
  | mk (x : Nat) (y : Nat)

inductive List (α : Type u)
  | nil
  | cons (head : α) (tail : List α)

-- Extract x coordinate from a point
def point_x : Point → Nat
  | Point.mk x _ => x

-- Get the y coordinate
def point_y : Point → Nat
  | Point.mk _ y => y

-- Create a point
def origin : Point :=
  Point.mk 0 0

-- Get the second element of a list
def list_second {α : Type u} : List α → Option α
  | List.nil => none
  | List.cons _ List.nil => none
  | List.cons _ (List.cons h _) => some h

-- Test
#eval point_x (Point.mk 3 4)     -- Expected: 3
#eval point_y (Point.mk 3 4)     -- Expected: 4
#eval list_second (List.cons 1 (List.cons 2 List.nil))  -- Expected: some 2
