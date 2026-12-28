# Frequently asked questions

## What should a budget guard stop, and what should it only warn about?

Stop actions that would exceed a hard cap on cost, steps, or time, because after the spend happens a warning is useless. Warn on soft signals such as unusually long prompts or rising retry rates, where the run may still be legitimate and a human or planner should decide.

## Why verify the budget decision instead of just counting?

Counting tells you what was spent; verification checks the decision against the policy, for example that a blocked call really would have exceeded the cap and an allowed call really fit. That catches accounting bugs, double-counting, and caps applied to the wrong run.

## How do I set caps for a new agent task?

Start from the cost of known-good runs, add headroom for one recovery attempt, and set the hard cap there. Caps copied from a different task either strangle normal work or fail to stop runaway loops.

## What should a budget-exceeded report contain?

The cap that was hit, spend so far by category, the call that was blocked, and whether partial results are usable. Without that, users cannot tell a runaway loop from a cap set too low.
