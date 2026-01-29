use pinocchio::{AccountView, Address, ProgramResult, error::ProgramError};
use solana_address::address_eq;

use crate::types::{U64_LEN, U64Bytes};


pub(crate) fn process_deposit(accounts: &[AccountView], inst_data: &[u8]) -> ProgramResult {

    //      INST DATA 
    
    let amount = if inst_data.len() < U64_LEN {
        return Err(ProgramError::InvalidInstructionData);
    } else {
        u64::from_le_bytes( unsafe { *(inst_data.as_ptr() as *const U64Bytes) })
    };
    if amount == 0 {
        return Err(ProgramError::InvalidInstructionData);
    }

    //      ACCOUNT SAFETY CHECKS

    let [owner_view, vault_view, _rest @ ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    if !owner_view.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }

    if vault_view.lamports() != 0 {
        return Err(ProgramError::AccountAlreadyInitialized);
    }
    if !vault_view.owned_by(&pinocchio_system::ID) {
        return Err(ProgramError::InvalidAccountOwner);
    }
    let (vault_addr, _) = Address::find_program_address(&[b"vault", owner_view.address().as_array()], &crate::ID);
    if !address_eq(&vault_addr, vault_view.address()) {
        return Err(ProgramError::InvalidAccountOwner);
    }

    //      BUSINESS LOGIC
    pinocchio_system::instructions::Transfer {
        from: owner_view,
        to: vault_view,
        lamports: amount
    }.invoke()?;

    Ok(())
}
