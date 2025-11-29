use anchor_lang::prelude::*;
use calculator from calculator.rs;


declare_id!("HzGuJfktJxavF1yGi1jYp8G2XkQVMticQ67vJCcQU3Uz");

#[program]
pub mod todo_app {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
