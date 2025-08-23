use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct TokenLotteryConfig {
    pub lottery_id: u64,
    pub bump: u8,
    pub winner: Option<Pubkey>,
    pub winner_chosen: bool,
    pub start_time: u64,
    pub end_time: u64,
    pub lottery_pot_amount: u64,
    pub total_tickets: u64,
    pub ticket_price: u64,
    pub authority: Pubkey,
    pub randomness_account: Pubkey,
}
