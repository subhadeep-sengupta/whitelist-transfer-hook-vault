#![cfg(test)]

use {
    anchor_lang::{
        solana_program::{
            self,
            instruction::{AccountMeta, Instruction},
            pubkey::Pubkey,
        },
        InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
    spl_associated_token_account_interface::{
        address::get_associated_token_address_with_program_id,
        instruction::create_associated_token_account,
    },
    spl_token_2022_interface::{instruction::transfer_checked, ID as TOKEN_2022_ID},
    whitelist_transfer_vault::ID as PROGRAM_ID,
};

// ── helper: sign and send ─────────────────────────────────────────────────────

fn send(
    svm: &mut LiteSVM,
    ixs: &[Instruction],
    payer: &Keypair,
    signers: &[&Keypair],
) -> litesvm::types::TransactionResult {
    svm.expire_blockhash();
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(ixs, Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), signers).unwrap();
    svm.send_transaction(tx)
}

// ── PDA helpers ───────────────────────────────────────────────────────────────

fn whitelist_config_pda(admin: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"whitelist_config", admin.as_ref()], &PROGRAM_ID).0
}

fn whitelist_entry_pda(user: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"whitelist_entry", user.as_ref()], &PROGRAM_ID).0
}

fn extra_meta_pda(mint: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(
        &[b"extra-account-metas", mint.as_ref()], // ✅ hyphen
        &PROGRAM_ID,
    )
    .0
}

// ── step helpers ──────────────────────────────────────────────────────────────

fn setup() -> (LiteSVM, Keypair) {
    let mut svm = LiteSVM::new();
    let payer = Keypair::new();
    svm.add_program(
        PROGRAM_ID,
        include_bytes!("../../../target/deploy/whitelist_transfer_vault.so"),
    );
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();
    (svm, payer)
}

fn step_initialize_whitelist_config(svm: &mut LiteSVM, admin: &Keypair) -> Pubkey {
    let whitelist_config = whitelist_config_pda(&admin.pubkey());

    let ix = Instruction::new_with_bytes(
        PROGRAM_ID,
        &whitelist_transfer_vault::instruction::InitializeWhitelistConfig {}.data(),
        whitelist_transfer_vault::accounts::InitializeWhitelistConfig {
            admin: admin.pubkey(),
            whitelist_config,
            system_program: solana_program::system_program::id(),
        }
        .to_account_metas(None),
    );

    send(svm, &[ix], admin, &[admin]).expect("initialize_whitelist_config failed");

    whitelist_config
}

fn step_initialize_mint(
    svm: &mut LiteSVM,
    admin: &Keypair,
    mint: &Keypair,
    whitelist_config: Pubkey,
) {
    let ix = Instruction::new_with_bytes(
        PROGRAM_ID,
        &whitelist_transfer_vault::instruction::InitializeMint {}.data(),
        whitelist_transfer_vault::accounts::InitializeMint {
            admin: admin.pubkey(),
            mint: mint.pubkey(),
            whitelist_config,
            system_program: solana_program::system_program::id(),
            token_program: TOKEN_2022_ID,
        }
        .to_account_metas(None),
    );

    send(svm, &[ix], admin, &[admin, mint]).expect("initialize_mint failed");
}

fn step_initialize_extra_account_meta_list(
    svm: &mut LiteSVM,
    admin: &Keypair,
    mint: &Pubkey,
    whitelist_config: Pubkey,
) -> Pubkey {
    let extra_meta = extra_meta_pda(mint);

    let ix = Instruction::new_with_bytes(
        PROGRAM_ID,
        &whitelist_transfer_vault::instruction::InitializeTransferHook {}.data(),
        whitelist_transfer_vault::accounts::InitializeExtraAccountMetaList {
            admin: admin.pubkey(),
            mint: *mint,
            whitelist_config,
            extra_meta_accounts: extra_meta,
            system_program: solana_program::system_program::id(),
        }
        .to_account_metas(None),
    );

    send(svm, &[ix], admin, &[admin]).expect("initialize_extra_account_meta_list failed");

    extra_meta
}

fn step_add_to_whitelist(
    svm: &mut LiteSVM,
    admin: &Keypair,
    user: &Pubkey,
    whitelist_config: Pubkey,
) -> Pubkey {
    let whitelist_entry = whitelist_entry_pda(user);

    let ix = Instruction::new_with_bytes(
        PROGRAM_ID,
        &whitelist_transfer_vault::instruction::AddToWhitelist { user: *user }.data(),
        whitelist_transfer_vault::accounts::AddToWhitelist {
            admin: admin.pubkey(),
            whitelist_entry,
            whitelist_config,
            system_program: solana_program::system_program::id(),
        }
        .to_account_metas(None),
    );

    send(svm, &[ix], admin, &[admin]).expect("add_to_whitelist failed");

    whitelist_entry
}

fn step_remove_from_whitelist(
    svm: &mut LiteSVM,
    admin: &Keypair,
    user: &Pubkey,
    whitelist_config: Pubkey,
) {
    let whitelist_entry = whitelist_entry_pda(user);

    let ix = Instruction::new_with_bytes(
        PROGRAM_ID,
        &whitelist_transfer_vault::instruction::RemoveFromWhitelist { user: *user }.data(),
        whitelist_transfer_vault::accounts::RemoveFromWhitelist {
            admin: admin.pubkey(),
            whitelist_entry,
            whitelist_config,
            system_program: solana_program::system_program::id(),
        }
        .to_account_metas(None),
    );

    send(svm, &[ix], admin, &[admin]).expect("remove_from_whitelist failed");
}

fn step_mint_tokens(
    svm: &mut LiteSVM,
    admin: &Keypair,
    mint: &Pubkey,
    recipient: &Pubkey,
    whitelist_config: Pubkey,
    amount: u64,
) {
    let whitelist_entry = whitelist_entry_pda(recipient);
    let recipient_ata =
        get_associated_token_address_with_program_id(recipient, mint, &TOKEN_2022_ID);

    let ix = Instruction::new_with_bytes(
        PROGRAM_ID,
        &whitelist_transfer_vault::instruction::MintToken { amount }.data(),
        whitelist_transfer_vault::accounts::MintToken {
            admin: admin.pubkey(),
            whitelist_config,
            mint: *mint,
            recipient: *recipient,
            whitelist_entry,
            recipient_ata,
            token_program: TOKEN_2022_ID,
            associated_token_program: spl_associated_token_account_interface::program::ID,
            system_program: solana_program::system_program::id(),
        }
        .to_account_metas(None),
    );

    send(svm, &[ix], admin, &[admin]).expect("mint_tokens failed");
}

/// Builds transfer_checked and appends extra accounts for the hook
fn build_transfer_ix(
    source: &Pubkey,
    mint: &Pubkey,
    destination: &Pubkey,
    authority: &Pubkey,
    extra_meta_pda: &Pubkey,
    whitelist_config: &Pubkey,
    whitelist_entry: &Pubkey,
    amount: u64,
    decimals: u8,
) -> Instruction {
    let mut ix = transfer_checked(
        &TOKEN_2022_ID,
        source,
        mint,
        destination,
        authority,
        &[],
        amount,
        decimals,
    )
    .unwrap();

    ix.accounts
        .push(AccountMeta::new_readonly(*extra_meta_pda, false));
    ix.accounts
        .push(AccountMeta::new_readonly(PROGRAM_ID, false));
    ix.accounts
        .push(AccountMeta::new_readonly(*whitelist_config, false));
    ix.accounts
        .push(AccountMeta::new_readonly(*whitelist_entry, false));

    ix
}
// ── tests ─────────────────────────────────────────────────────────────────────

#[test]
fn test_full_flow() {
    let (mut svm, admin) = setup();
    let recipient = Keypair::new();
    svm.airdrop(&recipient.pubkey(), 1_000_000_000).unwrap();

    let mint = Keypair::new();
    const DECIMALS: u8 = 6;
    const MINT_AMOUNT: u64 = 1_000 * 10u64.pow(6);
    const TRANSFER_AMOUNT: u64 = 10 * 10u64.pow(6);

    // 1. initialize whitelist config
    let whitelist_config = step_initialize_whitelist_config(&mut svm, &admin);
    println!("✅ whitelist_config: {}", whitelist_config);

    // 2. initialize mint with transfer hook extension
    step_initialize_mint(&mut svm, &admin, &mint, whitelist_config);
    println!("✅ mint: {}", mint.pubkey());

    // 3. initialize extra account meta list
    let extra_meta =
        step_initialize_extra_account_meta_list(&mut svm, &admin, &mint.pubkey(), whitelist_config);
    println!("✅ extra_meta_pda: {}", extra_meta);

    // 4. whitelist admin and recipient
    let admin_entry = step_add_to_whitelist(&mut svm, &admin, &admin.pubkey(), whitelist_config);
    step_add_to_whitelist(&mut svm, &admin, &recipient.pubkey(), whitelist_config);
    println!("✅ admin + recipient whitelisted");

    // 5. mint tokens to admin
    step_mint_tokens(
        &mut svm,
        &admin,
        &mint.pubkey(),
        &admin.pubkey(),
        whitelist_config,
        MINT_AMOUNT,
    );
    println!("✅ minted {} tokens to admin", MINT_AMOUNT);

    let admin_ata = get_associated_token_address_with_program_id(
        &admin.pubkey(),
        &mint.pubkey(),
        &TOKEN_2022_ID,
    );
    let recipient_ata = get_associated_token_address_with_program_id(
        &recipient.pubkey(),
        &mint.pubkey(),
        &TOKEN_2022_ID,
    );

    // create recipient ATA
    let create_dest_ata = create_associated_token_account(
        &admin.pubkey(),
        &recipient.pubkey(),
        &mint.pubkey(),
        &TOKEN_2022_ID,
    );
    send(&mut svm, &[create_dest_ata], &admin, &[&admin]).expect("create recipient ATA failed");

    // 6. transfer succeeds — admin is whitelisted
    let transfer_ok = build_transfer_ix(
        &admin_ata,
        &mint.pubkey(),
        &recipient_ata,
        &admin.pubkey(),
        &extra_meta,
        &whitelist_config,
        &admin_entry,
        TRANSFER_AMOUNT,
        DECIMALS,
    );
    send(&mut svm, &[transfer_ok], &admin, &[&admin])
        .expect("transfer should succeed when admin is whitelisted");
    println!("transfer succeeded (admin whitelisted)");

    // 7. remove admin from whitelist
    step_remove_from_whitelist(&mut svm, &admin, &admin.pubkey(), whitelist_config);
    println!("admin removed from whitelist");

    // 8. transfer FAILS — admin no longer whitelisted
    let transfer_fail = build_transfer_ix(
        &admin_ata,
        &mint.pubkey(),
        &recipient_ata,
        &admin.pubkey(),
        &extra_meta,
        &whitelist_config,
        &admin_entry,
        TRANSFER_AMOUNT,
        DECIMALS,
    );
    assert!(
        send(&mut svm, &[transfer_fail], &admin, &[&admin]).is_err(),
        "transfer should fail when admin is not whitelisted"
    );
    println!("transfer correctly rejected (admin not whitelisted)");

    // 9. re-add admin, transfer succeeds again
    step_add_to_whitelist(&mut svm, &admin, &admin.pubkey(), whitelist_config);
    let transfer_ok2 = build_transfer_ix(
        &admin_ata,
        &mint.pubkey(),
        &recipient_ata,
        &admin.pubkey(),
        &extra_meta,
        &whitelist_config,
        &admin_entry,
        TRANSFER_AMOUNT,
        DECIMALS,
    );
    send(&mut svm, &[transfer_ok2], &admin, &[&admin])
        .expect("transfer should succeed after re-whitelisting");
    println!("✅ transfer succeeded after re-whitelisting admin");
}

#[test]
fn test_unauthorized_cannot_whitelist() {
    let (mut svm, admin) = setup();
    let fake_admin = Keypair::new();
    svm.airdrop(&fake_admin.pubkey(), 1_000_000_000).unwrap();

    let whitelist_config = step_initialize_whitelist_config(&mut svm, &admin);

    let user = Keypair::new();
    let whitelist_entry = whitelist_entry_pda(&user.pubkey());

    let ix = Instruction::new_with_bytes(
        PROGRAM_ID,
        &whitelist_transfer_vault::instruction::AddToWhitelist {
            user: user.pubkey(),
        }
        .data(),
        whitelist_transfer_vault::accounts::AddToWhitelist {
            admin: fake_admin.pubkey(),
            whitelist_entry,
            whitelist_config,
            system_program: solana_program::system_program::id(),
        }
        .to_account_metas(None),
    );

    assert!(
        send(&mut svm, &[ix], &fake_admin, &[&fake_admin]).is_err(),
        "unauthorized admin should not be able to whitelist"
    );
    println!("unauthorized whitelist attempt rejected");
}

#[test]
fn test_cannot_mint_to_non_whitelisted_user() {
    let (mut svm, admin) = setup();
    let non_whitelisted = Keypair::new();

    let whitelist_config = step_initialize_whitelist_config(&mut svm, &admin);
    let mint = Keypair::new();
    step_initialize_mint(&mut svm, &admin, &mint, whitelist_config);

    // whitelist_entry PDA doesn't exist → AccountNotInitialized
    let whitelist_entry = whitelist_entry_pda(&non_whitelisted.pubkey());
    let recipient_ata = get_associated_token_address_with_program_id(
        &non_whitelisted.pubkey(),
        &mint.pubkey(),
        &TOKEN_2022_ID,
    );

    let ix = Instruction::new_with_bytes(
        PROGRAM_ID,
        &whitelist_transfer_vault::instruction::MintToken { amount: 1_000_000 }.data(),
        whitelist_transfer_vault::accounts::MintToken {
            admin: admin.pubkey(),
            whitelist_config,
            mint: mint.pubkey(),
            recipient: non_whitelisted.pubkey(),
            whitelist_entry,
            recipient_ata,
            token_program: TOKEN_2022_ID,
            associated_token_program: spl_associated_token_account_interface::program::ID,
            system_program: solana_program::system_program::id(),
        }
        .to_account_metas(None),
    );

    assert!(
        send(&mut svm, &[ix], &admin, &[&admin]).is_err(),
        "should not mint to non-whitelisted user"
    );
    println!(" mint to non-whitelisted user rejected");
}
