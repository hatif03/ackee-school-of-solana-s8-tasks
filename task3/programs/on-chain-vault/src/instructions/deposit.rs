//-------------------------------------------------------------------------------
///
/// TASK: Implement the deposit functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the user has enough balance to deposit
/// - Verify that the vault is not locked
/// - Transfer lamports from user to vault using CPI (Cross-Program Invocation)
/// - Emit a deposit event after successful transfer
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;
use anchor_lang::solana_program::system_instruction::transfer;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::DepositEvent;

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        mut,
        seeds = [b"vault", vault.vault_authority.as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

pub fn _deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    let user_info = ctx.accounts.user.to_account_info();
    let vault_info = ctx.accounts.vault.to_account_info();

    // Verify that the user has enough balance to deposit
    require!(user_info.lamports() >= amount, VaultError::InsufficientBalance);

    // Verify that the vault is not locked
    require!(!ctx.accounts.vault.locked, VaultError::VaultLocked);

    // Transfer lamports from user to vault using CPI
    let ix = transfer(&user_info.key(), &vault_info.key(), amount);
    invoke(
        &ix,
        &[
            user_info.clone(),
            vault_info.clone(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    // Emit deposit event
    emit!(DepositEvent {
        amount,
        user: ctx.accounts.user.key(),
        vault: ctx.accounts.vault.key(),
    });

    Ok(())
}