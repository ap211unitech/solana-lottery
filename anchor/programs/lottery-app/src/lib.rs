#![allow(deprecated)]

use anchor_lang::prelude::*;

mod constants;
mod instructions;
mod states;

use instructions::*;

declare_id!("GUqzFEu8aYAwqpBBAZHWKGTAVtecZw8P2CxtUuFwK5QK");

#[program]
pub mod lottery_app {
    use super::*;

    pub fn initialize_lottery(
        ctx: Context<InitializeLottery>,
        lottery_id: u64,
        start_time: u64,
        end_time: u64,
        ticket_price: u64,
    ) -> Result<()> {
        instructions::initialize_lottery(ctx, lottery_id, start_time, end_time, ticket_price)
    }
}
