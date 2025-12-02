//-------------------------------------------------------------------------------
///
/// TASK: Implement the add comment functionality for the Twitter program
/// 
/// Requirements:
/// - Validate that comment content doesn't exceed maximum length
/// - Initialize a new comment account with proper PDA seeds
/// - Set comment fields: content, author, parent tweet, and bump
/// - Use content hash in PDA seeds for unique comment identification
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;

use crate::errors::TwitterError;
use crate::states::*;
use anchor_lang::solana_program::hash::hash;
use anchor_lang::solana_program::{program::invoke_signed, system_instruction};

#[derive(Accounts)]
#[instruction(content: String)]
pub struct AddCommentContext<'info> {
    // TODO: Add required account constraints
    #[account(mut)]
    pub comment_author: Signer<'info>,
    pub tweet: Account<'info, Tweet>,
    /// CHECK: Created as a PDA inside the handler using known seeds
    /// [COMMENT_SEED, comment_author, sha256(content), tweet]. The key is
    /// verified against the derived PDA before account creation, and data is
    /// initialized by serializing the `Comment` struct. No other assumptions
    /// are made about existing state since the account is newly created.
    #[account(mut)]
    pub comment: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

pub fn add_comment(ctx: Context<AddCommentContext>, content: String) -> Result<()> {
    if content.as_bytes().len() > COMMENT_LENGTH {
        return Err(error!(TwitterError::CommentTooLong));
    }

    let tweet = &ctx.accounts.tweet;
    let payer = &ctx.accounts.comment_author;
    let comment_info = &ctx.accounts.comment;

    // Derive PDA and bump to match tests
    let content_hash_bytes = hash(content.as_bytes()).to_bytes();
    let payer_key = payer.key();
    let tweet_key = tweet.key();
    let seeds: [&[u8]; 4] = [
        COMMENT_SEED.as_bytes(),
        payer_key.as_ref(),
        &content_hash_bytes,
        tweet_key.as_ref(),
    ];
    let (expected_pda, bump) = Pubkey::find_program_address(&seeds, ctx.program_id);

    require_keys_eq!(comment_info.key(), expected_pda);

    // Create the account
    let rent = Rent::get()?;
    let space: u64 = (8 + Comment::INIT_SPACE) as u64;
    let lamports = rent.minimum_balance(space as usize);

    let create_ix = system_instruction::create_account(
        &payer_key,
        &expected_pda,
        lamports,
        space,
        ctx.program_id,
    );
    invoke_signed(
        &create_ix,
        &[
            payer.to_account_info(),
            comment_info.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[seeds[0], seeds[1], seeds[2], seeds[3], &[bump]]],
    )?;

    // Initialize data by serializing directly into the account
    let comment_ai = comment_info.to_account_info();
    let comment_data = Comment {
        comment_author: payer_key,
        parent_tweet: tweet_key,
        content: content,
        bump,
    };
    comment_data.try_serialize(&mut &mut comment_ai.data.borrow_mut()[..])?;

    Ok(())
}
