//-------------------------------------------------------------------------------
///
/// TASK: Implement the withdraw functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the vault is not locked
/// - Verify that the vault has enough balance to withdraw
/// - Transfer lamports from vault to vault authority
/// - Emit a withdraw event after successful transfer
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::WithdrawEvent;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub vault_authority: Signer<'info>,
    #[account(
        mut,
        seeds = [b"vault", vault_authority.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault_info = ctx.accounts.vault.to_account_info();
    let authority_info = ctx.accounts.vault_authority.to_account_info();

    // Verify that the vault is not locked
    require!(!ctx.accounts.vault.locked, VaultError::VaultLocked);

    // Get rent exempt minimum for the vault account
    let rent = Rent::get()?;
    let min_rent = rent.minimum_balance(vault_info.data_len());

    // Verify that the vault has enough balance to withdraw (including rent)
    let vault_lamports = **vault_info.lamports.borrow();
    require!(
        vault_lamports >= amount + min_rent,
        VaultError::InsufficientBalance
    );

    // Transfer lamports from vault to vault authority
    // For PDA accounts with data, we need to manually adjust lamports
    **vault_info.lamports.borrow_mut() -= amount;
    **authority_info.lamports.borrow_mut() += amount;

    // Emit withdraw event
    emit!(WithdrawEvent {
        amount,
        vault_authority: ctx.accounts.vault_authority.key(),
        vault: ctx.accounts.vault.key(),
    });

    Ok(())
}