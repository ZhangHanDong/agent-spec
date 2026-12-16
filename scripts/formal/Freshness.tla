------------------------- MODULE Freshness -------------------------
\* src/milestone/evidence.rs read(): one run and at most one edit.
\* All tests reported a pass. Every edit changes the tracked fingerprint.
CONSTANT CheckFreshness
VARIABLES phase, changed

Init == /\ phase = "running"
        /\ changed = FALSE

Edit == /\ ~changed
        /\ phase \in {"running", "checked", "saved"}
        /\ changed' = TRUE
        /\ UNCHANGED phase

Finish == /\ phase = "running"
          /\ phase' = IF changed THEN "blocked" ELSE "checked"
          /\ UNCHANGED changed

Publish == /\ phase = "checked"
           /\ phase' = "saved"
           /\ UNCHANGED changed

Read == /\ phase = "saved"
        /\ phase' = IF CheckFreshness /\ changed THEN "stale" ELSE "verified"
        /\ UNCHANGED changed

Done == /\ phase \in {"verified", "stale", "blocked"}
        /\ UNCHANGED <<phase, changed>>

Next == Edit \/ Finish \/ Publish \/ Read \/ Done
NoStalePass == (phase = "verified") => ~changed
====================================================================
