use anchor_lang::prelude::*;

use crate::{errors::ErrorCode, states::lottery::TokenLotteryConfig};
use switchboard_on_demand::RandomnessAccountData;

pub fn commit_randomness_account(ctx: Context<CommitRandomnessAccount>) -> Result<()> {
    let clock = Clock::get()?;

    if clock.unix_timestamp > (ctx.accounts.lottery.end_time as i64) {
        return Err(ErrorCode::LotteryNotCompleted.into());
    }

    if ctx.accounts.signer.key() != ctx.accounts.lottery.authority.key() {
        return Err(ErrorCode::NotAuthorized.into());
    }

    let randomness_data =
        RandomnessAccountData::parse(ctx.accounts.randomness_account.data.borrow()).unwrap();

    if randomness_data.seed_slot != clock.slot - 1 {
        return Err(ErrorCode::RandomnessAlreadyRevealed.into());
    }

    ctx.accounts.lottery.randomness_account = ctx.accounts.randomness_account.key();

    Ok(())
}

#[derive(Accounts)]
pub struct CommitRandomnessAccount<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"lottery", lottery.lottery_id.to_le_bytes().as_ref(), signer.key.as_ref()],
        bump
    )]
    pub lottery: Account<'info, TokenLotteryConfig>,

    /// CHECK: This account is checked by Switchboard program.
    pub randomness_account: UncheckedAccount<'info>,
}
