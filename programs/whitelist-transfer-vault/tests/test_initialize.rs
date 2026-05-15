use anchor_lang::{
    solana_program::{instruction::Instruction, pubkey::Pubkey},
    AccountDeserialize, InstructionData, ToAccountMetas,
};
use anchor_spl::{
    associated_token::get_associated_token_address_with_program_id,
    token_interface::spl_token_2022::{
        extension::{
            permanent_delegate::PermanentDelegate, transfer_hook::TransferHook,
            BaseStateWithExtensions, StateWithExtensions,
        },
        state::{Account as SplTokenAccount, Mint as SplMint},
    },
};
use litesvm::LiteSVM;
use solana_keypair::Keypair;
use solana_message::{Message, VersionedMessage};
use solana_signer::Signer;
use solana_transaction::versioned::VersionedTransaction;
use spl_tlv_account_resolution::solana_instruction;
use whitelist_transfer_hook::{accounts as hook_accounts, instruction as hook_instruction};
use whitelist_transfer_vault::{
    accounts, instruction, state::WhitelistEntry, MINT_SEED, VAULT_CONFIG_SEED, WHITELIST_SEED,
};

const TOKEN_2022_ID: Pubkey = anchor_spl::token_interface::spl_token_2022::ID;
const ASSOCIATED_TOKEN_ID: Pubkey = anchor_spl::associated_token::ID;
const SYSTEM_ID: Pubkey = anchor_lang::system_program::ID;

fn make_svm() -> (LiteSVM, Pubkey, Pubkey) {
    let program_id = whitelist_transfer_vault::id();
    let hook_program_id = whitelist_transfer_hook::id();
    let mut svm = LiteSVM::new().with_default_programs();
    let bytes = include_bytes!("../../../target/deploy/whitelist_transfer_vault.so");
    svm.add_program(program_id, bytes).unwrap();
    let hook_bytes = include_bytes!("../../../target/deploy/whitelist_transfer_hook.so");
    svm.add_program(hook_program_id, hook_bytes).unwrap();
    (svm, program_id, hook_program_id)
}

fn airdrop(svm: &mut LiteSVM, keys: &[&Pubkey]) {
    for k in keys {
        svm.airdrop(k, 10_000_000_000).unwrap();
    }
}

fn vault_pda(program_id: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[VAULT_CONFIG_SEED], program_id).0
}

fn mint_pda(program_id: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[MINT_SEED], program_id).0
}

fn extra_meta_pda(mint: &Pubkey, hook_program_id: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"extra-account-metas", mint.as_ref()], hook_program_id).0
}

fn ata(owner: &Pubkey, mint: &Pubkey) -> Pubkey {
    get_associated_token_address_with_program_id(owner, mint, &TOKEN_2022_ID)
}

fn whitelist_pda(user: &Pubkey, program_id: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[WHITELIST_SEED, user.as_ref()], program_id).0
}

fn send_tx(
    svm: &mut LiteSVM,
    payer: &Keypair,
    instructions: &[Instruction],
    signers: &[&Keypair],
) -> bool {
    let blockhash = svm.latest_blockhash();
    let mut all_signers = vec![payer];
    for s in signers {
        if s.pubkey() != payer.pubkey() {
            all_signers.push(s);
        }
    }
    let msg = Message::new_with_blockhash(instructions, Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &all_signers).unwrap();
    let result = svm.send_transaction(tx);
    if let Err(e) = &result {
        eprintln!("transaction failed: {e:?}");
    }
    result.is_ok()
}

fn ix_initialize(
    program_id: Pubkey,
    hook_program_id: Pubkey,
    admin: Pubkey,
) -> (Instruction, Instruction) {
    let vault = vault_pda(&program_id);
    let mint = mint_pda(&program_id);
    let vault_ata = ata(&vault, &mint);
    let extra = extra_meta_pda(&mint, &hook_program_id);

    let ix = Instruction::new_with_bytes(
        program_id,
        &instruction::Initialize {}.data(),
        accounts::Initialize {
            admin,
            vault_pda: vault,
            mint,
            vault_token_account: vault_ata,
            vault_whitelist_entry: whitelist_pda(&vault, &program_id),
            associated_token_program: ASSOCIATED_TOKEN_ID,
            token_program: TOKEN_2022_ID,
            system_program: SYSTEM_ID,
        }
        .to_account_metas(None),
    );

    let hook_ix = Instruction::new_with_bytes(
        hook_program_id,
        &hook_instruction::InitializeExtraAccountMetas {}.data(),
        hook_accounts::InitializeExtraAccountMetaList {
            payer: admin,
            mint,
            extra_account_meta_list: extra,
            system_program: SYSTEM_ID,
        }
        .to_account_metas(None),
    );

    (ix, hook_ix)
}

fn ix_add_to_whitelist(program_id: Pubkey, admin: Pubkey, user: Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        program_id,
        &instruction::AddToWhitelist { user }.data(),
        accounts::AddToWhitelist {
            admin,
            vault_pda: vault_pda(&program_id),
            whitelist_entry: whitelist_pda(&user, &program_id),
            system_program: SYSTEM_ID,
        }
        .to_account_metas(None),
    )
}

fn ix_remove_from_whitelist(program_id: Pubkey, admin: Pubkey, user: Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        program_id,
        &instruction::RemoveFromWhitelist { user }.data(),
        accounts::RemoveFromWhitelist {
            admin,
            vault_pda: vault_pda(&program_id),
            whitelist_entry: whitelist_pda(&user, &program_id),
        }
        .to_account_metas(None),
    )
}

fn ix_mint_to_user(program_id: Pubkey, admin: Pubkey, user: Pubkey, amount: u64) -> Instruction {
    let mint = mint_pda(&program_id);
    Instruction::new_with_bytes(
        program_id,
        &instruction::MintToken { amount }.data(),
        accounts::MintToken {
            admin,
            user,
            vault_pda: vault_pda(&program_id),
            mint,
            user_token_account: ata(&user, &mint),
            associated_token_program: ASSOCIATED_TOKEN_ID,
            token_program: TOKEN_2022_ID,
            system_program: SYSTEM_ID,
        }
        .to_account_metas(None),
    )
}

fn ix_deposit(
    program_id: Pubkey,
    hook_program_id: Pubkey,
    user: Pubkey,
    amount: u64,
) -> Instruction {
    let vault = vault_pda(&program_id);
    let mint = mint_pda(&program_id);
    let extra = extra_meta_pda(&mint, &hook_program_id);
    Instruction::new_with_bytes(
        program_id,
        &instruction::Deposit { amount }.data(),
        accounts::Deposit {
            user,
            vault_pda: vault,
            user_token_account: ata(&user, &mint),
            vault_token_account: ata(&vault, &mint),
            mint,
            user_whitelist_entry: whitelist_pda(&user, &program_id),
            vault_whitelist_entry: whitelist_pda(&vault, &program_id),
            extra_account_meta_list: extra,
            vault_program: program_id,
            hook_program: hook_program_id,
            token_program: TOKEN_2022_ID,
        }
        .to_account_metas(None),
    )
}

fn ix_withdraw(
    program_id: Pubkey,
    hook_program_id: Pubkey,
    user: Pubkey,
    amount: u64,
) -> Instruction {
    let vault = vault_pda(&program_id);
    let mint = mint_pda(&program_id);
    let extra = extra_meta_pda(&mint, &hook_program_id);
    Instruction::new_with_bytes(
        program_id,
        &instruction::Withdraw { amount }.data(),
        accounts::Withdraw {
            user,
            vault_pda: vault,
            vault_token_account: ata(&vault, &mint),
            user_token_account: ata(&user, &mint),
            mint,
            user_whitelist_entry: whitelist_pda(&user, &program_id),
            vault_whitelist_entry: whitelist_pda(&vault, &program_id),
            extra_account_meta_list: extra,
            vault_program: program_id,
            hook_program: hook_program_id,
            token_program: TOKEN_2022_ID,
        }
        .to_account_metas(None),
    )
}

fn ix_raw_transfer(
    program_id: Pubkey,
    hook_program_id: Pubkey,
    owner: Pubkey,
    destination_owner: Pubkey,
    amount: u64,
) -> Instruction {
    let mint = mint_pda(&program_id);
    let extra = extra_meta_pda(&mint, &hook_program_id);
    let source = ata(&owner, &mint);
    let destination = ata(&destination_owner, &mint);

    let mut ix = anchor_spl::token_interface::spl_token_2022::instruction::transfer_checked(
        &TOKEN_2022_ID,
        &source,
        &mint,
        &destination,
        &owner,
        &[],
        amount,
        6,
    )
    .unwrap();

    ix.accounts
        .push(solana_instruction::AccountMeta::new_readonly(
            program_id, false,
        ));
    ix.accounts
        .push(solana_instruction::AccountMeta::new_readonly(
            whitelist_pda(&owner, &program_id),
            false,
        ));
    ix.accounts
        .push(solana_instruction::AccountMeta::new_readonly(
            whitelist_pda(&destination_owner, &program_id),
            false,
        ));
    ix.accounts
        .push(solana_instruction::AccountMeta::new_readonly(extra, false));
    ix.accounts
        .push(solana_instruction::AccountMeta::new_readonly(
            hook_program_id,
            false,
        ));
    ix
}

fn get_token_amount(svm: &LiteSVM, account: Pubkey) -> u64 {
    let acc = svm.get_account(&account).unwrap();
    StateWithExtensions::<SplTokenAccount>::unpack(&acc.data)
        .unwrap()
        .base
        .amount
}

fn get_whitelist_balance(svm: &LiteSVM, user: Pubkey, program_id: &Pubkey) -> u64 {
    let pda = whitelist_pda(&user, program_id);
    let acc = svm.get_account(&pda).unwrap();
    WhitelistEntry::try_deserialize(&mut acc.data.as_slice())
        .unwrap()
        .balance
}

// ─── tests ────────────────────────────────────────────────────────────────────

#[test]
fn initialize_creates_vault_mint_and_extensions() {
    let (mut svm, program_id, hook_program_id) = make_svm();
    let admin = Keypair::new();
    airdrop(&mut svm, &[&admin.pubkey()]);

    let (ix, hook_ix) = ix_initialize(program_id, hook_program_id, admin.pubkey());
    assert!(send_tx(&mut svm, &admin, &[ix, hook_ix], &[]));

    let vault = vault_pda(&program_id);
    let mint = mint_pda(&program_id);
    let vault_ata = ata(&vault, &mint);
    let extra = extra_meta_pda(&mint, &hook_program_id);

    assert!(svm.get_account(&vault).is_some());
    assert!(svm.get_account(&vault_ata).is_some());
    assert!(svm.get_account(&extra).is_some());

    let mint_account = svm.get_account(&mint).unwrap();
    let mint_state = StateWithExtensions::<SplMint>::unpack(&mint_account.data).unwrap();
    assert!(mint_state.get_extension::<TransferHook>().is_ok());
    assert!(mint_state.get_extension::<PermanentDelegate>().is_ok());
}

#[test]
fn whitelisted_users_can_deposit_withdraw_and_transfer() {
    println!(
        "whitelist_transfer_hook::id() = {}",
        whitelist_transfer_hook::id()
    );
    println!(
        "hook_program_id used in test = {}",
        whitelist_transfer_hook::ID
    );
    println!(
        "expected TRANSFER_HOOK_PROGRAM_ID = {}",
        whitelist_transfer_vault::TRANSFER_HOOK_PROGRAM_ID
    );
    let (mut svm, program_id, hook_program_id) = make_svm();
    let admin = Keypair::new();
    let alice = Keypair::new();
    let bob = Keypair::new();
    airdrop(&mut svm, &[&admin.pubkey(), &alice.pubkey(), &bob.pubkey()]);

    let (ix, hook_ix) = ix_initialize(program_id, hook_program_id, admin.pubkey());
    assert!(send_tx(&mut svm, &admin, &[ix, hook_ix], &[]));

    assert!(send_tx(
        &mut svm,
        &admin,
        &[ix_add_to_whitelist(
            program_id,
            admin.pubkey(),
            alice.pubkey()
        )],
        &[]
    ));
    assert!(send_tx(
        &mut svm,
        &admin,
        &[ix_add_to_whitelist(
            program_id,
            admin.pubkey(),
            bob.pubkey()
        )],
        &[]
    ));
    assert!(send_tx(
        &mut svm,
        &admin,
        &[ix_mint_to_user(
            program_id,
            admin.pubkey(),
            alice.pubkey(),
            1_000
        )],
        &[]
    ));
    assert!(send_tx(
        &mut svm,
        &admin,
        &[ix_mint_to_user(program_id, admin.pubkey(), bob.pubkey(), 0)],
        &[]
    ));

    let vault = vault_pda(&program_id);
    let mint = mint_pda(&program_id);
    let vault_ata = ata(&vault, &mint);
    let bob_ata = ata(&bob.pubkey(), &mint);

    assert!(send_tx(
        &mut svm,
        &alice,
        &[ix_deposit(program_id, hook_program_id, alice.pubkey(), 400)],
        &[]
    ));
    assert_eq!(get_token_amount(&svm, vault_ata), 400);
    assert_eq!(
        get_whitelist_balance(&svm, alice.pubkey(), &program_id),
        400
    );

    assert!(send_tx(
        &mut svm,
        &alice,
        &[ix_withdraw(
            program_id,
            hook_program_id,
            alice.pubkey(),
            150
        )],
        &[]
    ));
    assert_eq!(get_token_amount(&svm, vault_ata), 250);
    assert_eq!(
        get_whitelist_balance(&svm, alice.pubkey(), &program_id),
        250
    );

    assert!(send_tx(
        &mut svm,
        &alice,
        &[ix_raw_transfer(
            program_id,
            hook_program_id,
            alice.pubkey(),
            bob.pubkey(),
            100
        )],
        &[]
    ));
    assert_eq!(get_token_amount(&svm, bob_ata), 100);
}
