#![allow(deprecated)]

use anchor_lang::prelude::*;

mod constants;
mod errors;
mod instructions;
mod states;

use instructions::*;

declare_id!("GUqzFEu8aYAwqpBBAZHWKGTAVtecZw8P2CxtUuFwK5QK");

#[program]
pub mod lottery_app {
    use super::*;

    pub fn initialize_config(
        ctx: Context<InitializeConfig>,
        lottery_id: u64,
        start_time: u64,
        end_time: u64,
        ticket_price: u64,
    ) -> Result<()> {
        instructions::initialize_config(ctx, lottery_id, start_time, end_time, ticket_price)
    }

    pub fn initialize_lottery(
        ctx: Context<InitializeLottery>,
        name: String,
        symbol: String,
        uri: String,
    ) -> Result<()> {
        instructions::initialize_lottery(ctx, name, symbol, uri)
    }

    pub fn buy_ticket(ctx: Context<BuyLotteryTicket>) -> Result<()> {
        instructions::buy_lottery_ticket(ctx)
    }

    pub fn commit_randomness_account(ctx: Context<CommitRandomnessAccount>) -> Result<()> {
        instructions::commit_randomness_account(ctx)
    }

    pub fn reveal_winner(ctx: Context<RevealWinner>) -> Result<()> {
        instructions::reveal_winner(ctx)
    }

    pub fn claim_prize(ctx: Context<ClaimPrize>) -> Result<()> {
        instructions::claim_prize(ctx)
    }
}
