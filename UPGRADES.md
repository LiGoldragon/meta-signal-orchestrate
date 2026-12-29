# Upgrades

## 10.0.1: Logos

Move the declaration from Ethos to Logos and build it with Logos Zero 55.0.0.
No public Rust names or wire forms change from 10.0.0. The meta greeting
stays the same; this generator move does not require a coordinated switch.

## 10.0.0: no stored text budget

This adopts the contract from the Orchestrate night work. The text budget
already did not bound the parser: the translator reads within the limits
provided by its launcher. Change those limits at the launcher and restart.

The meta contract keeps `Read`, now answered by `Unset`. It removes
`Configure`, `Seed`, `TextBudget`, and their replies. The greeting changes:
do not mix the old and new Orchestrate daemon, translator, and clients.
Use the matched Home cut that launches the translator directly, without a
seed file, wrapper, or seed pre-start check. The independent Orchestrate
tests pinned to 9.0.0 still describe the old contract.
