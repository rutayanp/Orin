-- Specification for a new mutation after the replay lookup.
def nextRevision (approved : Bool) (expected current : Nat) : Option Nat :=
  if approved && expected == current then some (current + 1) else none

theorem denied (expected current : Nat) :
    nextRevision false expected current = none := by
  simp [nextRevision]

theorem stale (expected current : Nat) (h : expected ≠ current) :
    nextRevision true expected current = none := by
  simp [nextRevision, h]

theorem oneWinner (current : Nat) :
    nextRevision true current current = some (current + 1) ∧
    nextRevision true current (current + 1) = none := by
  constructor
  · simp [nextRevision]
  · apply stale
    omega
