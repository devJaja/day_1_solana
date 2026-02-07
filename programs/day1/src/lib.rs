use anchor_lang::prelude::*;

declare_id!("4D9yjhwVmqXtTK4HHfxyzyVoNvCYhYBBCkModzMqysPK");

#[program]
pub mod day1 {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Hello, Hacker");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
