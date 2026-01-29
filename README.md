# Pinocchio Vault
Vault program written in the lightweight Pinocchio framework.


## Instructions
### Deposit (amount: u64)
Deposits lamports in to the vault.
### Withdraw
Withdraw all lamports from the vault, effectively closing the vault.

## Why Pinocchio
Pinocchio is a lightweight, no-copy framework which removes expensive operations such as serializing and deserializing accounts by performing in-memory read and writes.
This reduces the CU's required to perform an instruction substantially compared to other popular frameworks such as Anchor, or even Native.
However, this is at some cost of more verbose code, and less built-in safeguards and account safety checks.
