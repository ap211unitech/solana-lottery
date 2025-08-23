use anchor_lang::prelude::*;

use crate::{constants::ANCHOR_DESCRIMINATOR_SIZE, states::lottery::TokenLotteryConfig};

pub fn initialize_lottery(
    ctx: Context<InitializeLottery>,
    lottery_id: u64,
    start_time: u64,
    end_time: u64,
    ticket_price: u64,
) -> Result<()> {
    *ctx.accounts.lottery = TokenLotteryConfig {
        lottery_id,
        bump: ctx.bumps.lottery,
        winner: None,
        winner_chosen: false,
        start_time,
        end_time,
        lottery_pot_amount: 0,
        total_tickets: 0,
        ticket_price,
        authority: ctx.accounts.signer.key(),
        randomness_account: Pubkey::default(),
    };
    Ok(())
}

#[derive(Accounts)]
#[instruction(lottery_id: u64)]
pub struct InitializeLottery<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init,
        payer = signer,
        space = (ANCHOR_DESCRIMINATOR_SIZE as usize) + TokenLotteryConfig::INIT_SPACE,
        seeds = [b"lottery", lottery_id.to_le_bytes().as_ref(), signer.key.as_ref()],
        bump
    )]
    pub lottery: Account<'info, TokenLotteryConfig>,

    pub system_program: Program<'info, System>,
}
