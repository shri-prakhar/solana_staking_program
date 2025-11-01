use anchor_lang::prelude::*;
use anchor_lang::system_program::{Transfer , transfer};

declare_id!("4NwnPMrk8cCcDGyygzDRwRoJxw8tqv62jSqsh6oim8Pb");
const POINT_PER_SOL:u64 = 1_000_000;
const LAMPORTS_PER_SOL:u64 = 1_000_000_000;
const SECONDS_PER_DAY:u64 = 86_400;


#[program]
pub mod staking_program {
    use super::*;

    pub fn create_pda_account(ctx: Context<CreatePdaAccount>) -> Result<()> {
        let pda_account =  &mut ctx.accounts.pda_account;
        let clock  = Clock::get()?;

        pda_account.owner = *ctx.accounts.payer.key;
        pda_account.staked_amount = 0;
        pda_account.total_points = 0;
        pda_account.last_updated_time = clock.unix_timestamp;
        pda_account.bump = ctx.bumps.pda_account;
        pda_account.vault_bump = ctx.bumps.vault;

        msg!("PDA account created successfully");
        Ok(())
    }
    pub fn stake(ctx: Context<Stake> , amount : u64) -> Result<()> {
        require!(amount > 0 , StakeError::InvalidAmount);
        let pda_account = &mut ctx.accounts.pda_account;

        let clock = Clock::get()?;
        update_points(pda_account, clock.unix_timestamp)?;
        let cpi_context = CpiContext::new(
            ctx.accounts.system_program.to_account_info(), 
            Transfer{
                from:ctx.accounts.user.to_account_info(),
                to: ctx.accounts.vault.to_account_info()
            }
        );
        transfer(cpi_context, amount)?;

        pda_account.staked_amount = pda_account.staked_amount.checked_add(amount).ok_or(StakeError::OverFlow)?;
        msg!("Staked {} lamports. Total staked: {}, Total points: {}", 
             amount, pda_account.staked_amount, pda_account.total_points / POINT_PER_SOL);
        Ok(())
    }
    pub fn unstake(ctx: Context<UnStake> , amount: u64) -> Result<()> {
        require!(amount> 0 , StakeError::InvalidAmount);
        let pda_account =  &mut ctx.accounts.pda_account;
        let user_key = ctx.accounts.user.key();
        let clock = Clock::get()?;


        require!(pda_account.staked_amount >= amount , StakeError::InvalidAmount);

        update_points(pda_account, clock.unix_timestamp)?;


        let seeds = &[
            b"client-Vault",
            user_key.as_ref(),
            &[pda_account.vault_bump]
        ];

        let signers =  &[&seeds[..]];

        let cpi_context =  CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
             Transfer{
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.user.to_account_info()
             },
             signers
            );
        
        transfer(cpi_context, amount)?;
        
        pda_account.staked_amount = pda_account.staked_amount.checked_sub(amount).ok_or(StakeError::OverFlow)?;

        msg!("Staked {} lamports. Remaining Staked Amount: {}, Total points: {}", 
        amount, pda_account.staked_amount, pda_account.total_points / POINT_PER_SOL);
        Ok(())
    }
    pub fn claim_points(ctx: Context<ClaimPoints>) -> Result<()> {
        let pda_account = &mut ctx.accounts.pda_account;
        let clock = Clock::get()?;
        update_points(pda_account, clock.unix_timestamp)?;
        let claimable_points = pda_account.total_points/POINT_PER_SOL;

        msg!("User has {} claimable points", claimable_points);

        pda_account.total_points = 0;

        Ok(())
    }   
    pub fn get_points(ctx: Context<GetPoints>) -> Result<()> {
        let pda_account = &mut ctx.accounts.pda_account;
        let clock = Clock::get()?;

        update_points(pda_account, clock.unix_timestamp)?;

        let time_elapsed = clock.unix_timestamp.checked_sub(pda_account.last_updated_time).ok_or(StakeError::InVaildTimeStamp)? as u64;
        let new_points = calculate_points_earned(pda_account.staked_amount, time_elapsed)?;

        pda_account.total_points = pda_account.total_points.checked_add(new_points).ok_or(StakeError::OverFlow)?;


        msg!("Current points: {}, Staked amount: {} SOL", 
            pda_account.total_points / POINT_PER_SOL, 
            pda_account.staked_amount / LAMPORTS_PER_SOL);
        Ok(())
    }
}

fn update_points(pda_account : &mut StakeAccount , current_time: i64) -> Result<()>{

    let time_elapsed = current_time.checked_sub(pda_account.last_updated_time).ok_or(StakeError::InVaildTimeStamp)? as u64;

    if time_elapsed > 0 && pda_account.staked_amount > 0{
        let new_points= calculate_points_earned(pda_account.staked_amount , time_elapsed)?;
        pda_account.total_points = pda_account.total_points.checked_add(new_points).ok_or(StakeError::OverFlow)?;
    }
    Ok(())
} 

fn calculate_points_earned(staked_amount : u64 , time_elapsed_seconds: u64 ) -> Result<(u64)>{
    let points = (staked_amount as u128 )
    .checked_mul(time_elapsed_seconds as u128)
    .ok_or(StakeError::OverFlow)?
    .checked_mul(LAMPORTS_PER_SOL as u128)
    .ok_or(StakeError::OverFlow)?
    .checked_div(POINT_PER_SOL as u128 )
    .ok_or(StakeError::OverFlow)?
    .checked_div(SECONDS_PER_DAY as u128)
    .ok_or(StakeError::OverFlow)?;

    Ok(points as u64)
}

#[account]
pub struct Vault{

}

#[account]

pub struct StakeAccount{
    pub owner : Pubkey,
    pub staked_amount : u64 , 
    pub total_points : u64,
    pub last_updated_time: i64 ,
    pub bump : u8,
    pub vault: Pubkey,
    pub vault_bump: u8,
}

#[derive(Accounts)]
pub struct CreatePdaAccount<'info>{
    #[account(mut)]
    pub payer : Signer<'info>,

    #[account(
        init,
        payer=payer,
        space = 8 + 32 + 8 + 8 + 8 + 1 + 32 + 1,
        seeds = [b"client1" , payer.key().as_ref()],
        bump
    )]
    pub pda_account : Account<'info , StakeAccount>,

    #[account(
        mut,
        seeds = [b"client-Vault" , payer.key().as_ref()],
        bump,
    )]
    pub vault: SystemAccount<'info>,

    pub system_program : Program<'info , System>
}

#[derive(Accounts)]

pub struct Stake<'info>{
    #[account(mut)]
    pub user : Signer<'info>,

    #[account(
        mut,
        seeds = [b"client1" , user.key().as_ref()],
        bump = pda_account.bump,
        constraint = pda_account.owner == user.key() @ StakeError::Unauthorized 
    )]
    pub pda_account : Account<'info , StakeAccount>,
        #[account(
        mut,
        seeds = [b"client-Vault" , user.key().as_ref()],
        bump,
    )]
    pub vault: SystemAccount<'info>,
    pub system_program: Program<'info , System>,
}

#[derive(Accounts)]

pub struct UnStake<'info>{
    #[account(mut)]
    pub user:Signer<'info>,

    #[account(
        mut,
        seeds = [b"client1" , user.key().as_ref()],
        bump = pda_account.bump,
        constraint = pda_account.owner == user.key() @ StakeError::Unauthorized 
    )]

    pub pda_account : Account<'info , StakeAccount> , 
    #[account(
        mut,
        seeds = [b"client-Vault" , user.key().as_ref()],
        bump,
    )]
    pub vault: SystemAccount<'info>,
    pub system_program : Program<'info , System>
}

#[derive(Accounts)]

pub struct ClaimPoints<'info>{
    #[account(mut)]
    pub user : Signer<'info>,

    #[account(
        mut ,
        seeds = [b"client1" , user.key().as_ref()],
        bump = pda_account.bump,
        constraint = pda_account.owner == user.key() @ StakeError::Unauthorized
    )]
    pub pda_account : Account<'info , StakeAccount>
}


#[derive(Accounts)]

pub struct GetPoints<'info>{
    #[account(mut)]
    pub user : Signer<'info>,

    #[account(
        mut , 
        seeds = [b"client1" , user.key().as_ref()],
        bump = pda_account.bump,
        constraint = pda_account.owner == user.key() @ StakeError::Unauthorized
    )]
    pub pda_account : Account<'info  , StakeAccount>,

}

#[error_code]
pub enum StakeError{
    #[msg("Unauthorized Access")]
    Unauthorized,
    #[msg("Invalid Timestamp")]
    InVaildTimeStamp,
    #[msg("Result Overflow")]
    OverFlow,
    #[msg("Invalid Amount")]
    InvalidAmount,

}