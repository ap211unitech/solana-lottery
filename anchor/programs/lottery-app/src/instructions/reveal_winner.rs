use anchor_lang::prelude::*;

use crate::{errors::ErrorCode, states::lottery::TokenLotteryConfig};
use switchboard_on_demand::RandomnessAccountData;

pub fn reveal_winner(ctx: Context<RevealWinner>) -> Result<()> {
    let clock = Clock::get()?;

    if ctx.accounts.signer.key() != ctx.accounts.lottery.authority.key() {
        return Err(ErrorCode::NotAuthorized.into());
    }

    if ctx.accounts.randomness_account.key() != ctx.accounts.lottery.randomness_account.key() {
        return Err(ErrorCode::IncorrectRandomnessAccount.into());
    }

    if clock.unix_timestamp < (ctx.accounts.lottery.end_time as i64) {
        return Err(ErrorCode::LotteryNotCompleted.into());
    }

    require!(
        ctx.accounts.lottery.winner_chosen == false,
        ErrorCode::WinnerChosen
    );

    let randomness_data =
        RandomnessAccountData::parse(ctx.accounts.randomness_account.data.borrow()).unwrap();

    let revealed_random_value = randomness_data
        .get_value(&clock)
        .map_err(|_| ErrorCode::RandomnessNotResolved)?;

    msg!("Randomness result: {}", revealed_random_value[0]);
    msg!("Ticket num: {}", ctx.accounts.lottery.total_tickets);

    let randomness_result = revealed_random_value[0] as u64 % ctx.accounts.lottery.total_tickets;

    msg!("Winner: {}", randomness_result);

    ctx.accounts.lottery.winner = Some(randomness_result);
    ctx.accounts.lottery.winner_chosen = true;

    Ok(())
}

#[derive(Accounts)]
pub struct RevealWinner<'info> {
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
