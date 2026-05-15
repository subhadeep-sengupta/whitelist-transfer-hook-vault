use crate::VAULT_PROGRAM_ID;
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount};
use spl_tlv_account_resolution::state::ExtraAccountMetaList;
use spl_transfer_hook_interface::instruction::{ExecuteInstruction, TransferHookInstruction};

#[derive(Accounts)]
pub struct Execute<'info> {
    pub source_token_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub destination_token_account: InterfaceAccount<'info, TokenAccount>,
    /// CHECK: Token-2022 supplies the source owner or delegate.
    pub authority: UncheckedAccount<'info>,
    #[account(seeds = [b"extra-account-metas", mint.key().as_ref()], bump)]
    /// CHECK: TLV validation state for the transfer-hook interface.
    pub extra_account_meta_list: UncheckedAccount<'info>,
    /// CHECK: Used as the external PDA program id for whitelist account resolution.
    #[account(address = VAULT_PROGRAM_ID)]
    pub vault_program: UncheckedAccount<'info>,
    /// CHECK: Deserialized manually because this account is owned by the vault program.
    pub source_whitelist_entry: UncheckedAccount<'info>,
    /// CHECK: Deserialized manually because this account is owned by the vault program.
    pub destination_whitelist_entry: UncheckedAccount<'info>,
}

pub fn execute(ctx: Context<Execute>, amount: u64) -> Result<()> {
    // Re-check the passed accounts against the TLV recipe. This catches clients/tests that
    // try to pass a different whitelist PDA than the one the hook expects.
    let instruction_data = TransferHookInstruction::Execute { amount }.pack();
    let validation_data = ctx.accounts.extra_account_meta_list.try_borrow_data()?;
    ExtraAccountMetaList::check_account_infos::<ExecuteInstruction>(
        &ctx.accounts.to_account_infos(),
        &instruction_data,
        ctx.program_id,
        &validation_data,
    )?;

    Ok(())
}
