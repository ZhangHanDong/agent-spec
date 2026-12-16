import Lean

/- The last step of src/milestone/evidence.rs::read, after checking the
   receipt. Each item has one verdict. Counts are mathematical naturals. -/
inductive Verdict where
  | pending | reviewed | pass | fail | skip | uncertain | stale
  deriving DecidableEq

open Verdict

def passes (v : Verdict) := decide (v = pass)
def reviewedCount (xs : List Verdict) := xs.countP (fun v => decide (v = reviewed))

def verified (counts : Verdict → Bool) (isStale : Bool) (xs : List Verdict) : Prop :=
  isStale = false ∧ xs.countP counts + reviewedCount xs = xs.length

theorem bounded (xs : List Verdict) :
    xs.countP passes + reviewedCount xs ≤ xs.length := by
  induction xs with
  | nil => simp [reviewedCount]
  | cons x xs ih =>
    unfold reviewedCount at *
    cases x <;> simp [passes] at * <;> omega

theorem acceptance_iff (isStale : Bool) (xs : List Verdict) :
    verified passes isStale xs ↔ isStale = false ∧ ∀ x ∈ xs, x = pass ∨ x = reviewed := by
  unfold verified
  apply and_congr_right
  intro _
  induction xs with
  | nil => simp [reviewedCount]
  | cons x xs ih =>
    have h := bounded xs
    simp only [List.forall_mem_cons]
    rw [← ih]
    unfold reviewedCount at *
    cases x <;> simp [passes] at * <;> omega

def rejectsSkip (counts : Verdict → Bool) : Prop :=
  ∀ isStale xs, skip ∈ xs → ¬ verified counts isStale xs

theorem skipped_never_verifies : rejectsSkip passes := by
  intro isStale xs h ok
  have disjunction := ((acceptance_iff isStale xs).mp ok).2 skip h
  cases disjunction <;> contradiction

-- Change only the predicate. The same safety property fails on [skip].
def countSkipAsPass (v : Verdict) := passes v || decide (v = skip)

theorem catches_count_skip_as_pass : ¬ rejectsSkip countSkipAsPass := by
  intro safe
  apply safe false [skip] (by simp)
  unfold verified reviewedCount
  decide

-- Report actual dependencies among these lemmas and audit transitive axioms.
open Lean in
run_cmd do
  let lemmas := #[``bounded, ``acceptance_iff, ``skipped_never_verifies, ``catches_count_skip_as_pass]
  for name in lemmas do
    let info ← getConstInfo name
    let axioms ← collectAxioms name
    for axiomName in axioms do
      unless #[``propext, ``Classical.choice, ``Quot.sound].contains axiomName do
        throwError "unexpected axiom {axiomName} in {name}"
    IO.println s!"PROVED {name} {axioms}"
    for dep in lemmas do
      if info.getUsedConstantsAsSet.contains dep then
        IO.println s!"DEP {dep} {name}"
