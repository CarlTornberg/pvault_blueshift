use pinocchio::{AccountView, Address, ProgramResult, cpi::Signer, error::ProgramError, instruction::seeds};
use solana_address::address_eq;

pub(crate) fn process_withdraw(accounts: &[AccountView]) -> ProgramResult {

    //      ACCOUNT VIEWS
    let [owner_view, vault_view, _rest_views @ ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if !owner_view.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }
    if vault_view.lamports() == 0 {
        return Err(ProgramError::UninitializedAccount);
    }
    if !vault_view.owned_by(&pinocchio_system::ID) {
        return Err(ProgramError::InvalidAccountOwner);
    }
    let (vault_addr, vault_bump) = Address::find_program_address(&[b"vault", owner_view.address().as_array()], &crate::ID);
    if !address_eq(&vault_addr, vault_view.address()) {
        return Err(ProgramError::InvalidAccountOwner);
    }

    //      BUSINESS LOGIC
    let vault_bump = &[vault_bump];
    let vault_signer = seeds!(
        b"vault",
        owner_view.address().as_ref(),
        vault_bump
    );
    pinocchio_system::instructions::Transfer {
        from: vault_view,
        to: owner_view,
        lamports: vault_view.lamports(),
    }.invoke_signed(&[Signer::from(&vault_signer)])?;

    Ok(())
}
