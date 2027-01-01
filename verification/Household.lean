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

def keepExcept (items : List Nat) (key : Nat) : List Nat :=
  if key ∈ items then items.filter (fun x => x == key) else items

theorem missingUnchanged (items : List Nat) (key : Nat) (h : key ∉ items) :
    keepExcept items key = items := by
  simp [keepExcept, h]

theorem exceptionSurvives (items : List Nat) (key : Nat) (h : key ∈ items) :
    key ∈ keepExcept items key := by
  simp [keepExcept, h]

def eligible (due untilTime now : Nat) (done : Bool) : Prop :=
  done = false ∧ due ≤ now ∧ untilTime ≤ now

theorem noEarly (due untilTime now : Nat) (done : Bool) (h : now < due) :
    ¬ eligible due untilTime now done := by
  intro e
  exact Nat.not_le_of_gt h e.2.1

theorem exclusiveLease (due now t : Nat) (h : t < now + 30) :
    ¬ eligible due (now + 30) t false := by
  intro e
  exact Nat.not_le_of_gt h e.2.2

theorem deliveredTerminal (due untilTime now : Nat) :
    ¬ eligible due untilTime now true := by
  simp [eligible]
