use anchor_lang::prelude::*;

declare_id!("E67wsn9ogUQUTyrZxPb6EQHR366qviJzC7hBqZz6CygU");

#[program]
pub mod kozatsky_business {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
