use anchor_lang::{prelude::Pubkey, InstructionData, ToAccountMetas};
use litesvm::{types::FailedTransactionMetadata, LiteSVM};
use litesvm_token::{get_spl_account, spl_token, CreateAssociatedTokenAccount, CreateMint, MintTo};
use solana_address::Address;
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_message::Message;
use solana_signer::Signer;
use solana_transaction::Transaction;
use std::path::PathBuf;

const LSVM_EXPECT_ERROR: &str = "LSVM error";

struct VaultTestContext {
    svm: LiteSVM,
    user: Keypair,
    mint: Address,
    vault_state: Pubkey,
    user_token_acc: Address,
    vault_token_account: Address,
    bump: u8,
}

fn to_address(pubkey: Pubkey) -> Address {
    pubkey.to_bytes().into()
}

fn to_pubkey(address: Address) -> Pubkey {
    address.to_bytes().into()
}

fn read_program_bytes() -> Vec<u8> {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("../../target/deploy/vault.so");
    std::fs::read(path).expect("vault.so not found, run `anchor build`")
}

fn build_instruction<A, D>(accounts: A, args: D) -> Instruction
where
    A: ToAccountMetas,
    D: InstructionData,
{
    let accounts = accounts
        .to_account_metas(None)
        .into_iter()
        .map(|meta| AccountMeta {
            pubkey: to_address(meta.pubkey),
            is_signer: meta.is_signer,
            is_writable: meta.is_writable,
        })
        .collect();

    Instruction {
        program_id: to_address(crate::ID),
        accounts,
        data: args.data(),
    }
}

fn setup() -> VaultTestContext {
    let mut svm = LiteSVM::new();
    svm.add_program(to_address(crate::ID), &read_program_bytes())
        .expect(LSVM_EXPECT_ERROR);

    let user = Keypair::new();
    svm.airdrop(&user.pubkey(), 10_000_000_000)
        .expect(LSVM_EXPECT_ERROR);

    let mint = CreateMint::new(&mut svm, &user)
        .decimals(9)
        .send()
        .expect(LSVM_EXPECT_ERROR);

    let user_token_acc = CreateAssociatedTokenAccount::new(&mut svm, &user, &mint)
        .owner(&user.pubkey())
        .send()
        .expect(LSVM_EXPECT_ERROR);

    MintTo::new(&mut svm, &user, &mint, &user_token_acc, 1_000_000_000)
        .send()
        .expect(LSVM_EXPECT_ERROR);

    let owner_pubkey = to_pubkey(user.pubkey());
    let mint_pubkey = to_pubkey(mint);
    let (vault_state, bump) =
        Pubkey::find_program_address(&[b"vault_state", owner_pubkey.as_ref()], &crate::ID);

    let vault_token_account =
        anchor_spl::associated_token::get_associated_token_address_with_program_id(
            &vault_state,
            &mint_pubkey,
            &anchor_spl::token::ID,
        );

    VaultTestContext {
        svm,
        user,
        mint,
        vault_state,
        user_token_acc,
        vault_token_account: to_address(vault_token_account),
        bump,
    }
}

fn initialize(vctx: &mut VaultTestContext) -> Result<(), FailedTransactionMetadata> {
    let ix = build_instruction(
        crate::accounts::Initialize {
            owner: to_pubkey(vctx.user.pubkey()),
            mint: to_pubkey(vctx.mint),
            vault_state: vctx.vault_state,
            vault_token_account: to_pubkey(vctx.vault_token_account),
            owner_token_account: to_pubkey(vctx.user_token_acc),
            associated_token_program: anchor_spl::associated_token::ID,
            token_program: anchor_spl::token::ID,
            system_program: anchor_lang::system_program::ID,
        },
        crate::instruction::Initialize {},
    );

    let tx = Transaction::new(
        &[&vctx.user],
        Message::new(&[ix], Some(&vctx.user.pubkey())),
        vctx.svm.latest_blockhash(),
    );

    vctx.svm.send_transaction(tx)?;
    Ok(())
}

fn deposit(vctx: &mut VaultTestContext) -> Result<(), FailedTransactionMetadata> {
    let ix = build_instruction(
        crate::accounts::Deposit {
            owner: to_pubkey(vctx.user.pubkey()),
            mint: to_pubkey(vctx.mint),
            vault_state: vctx.vault_state,
            vault_token_acc: to_pubkey(vctx.vault_token_account),
            owner_token_acc: to_pubkey(vctx.user_token_acc),
            token_program: anchor_spl::token::ID,
            system_program: anchor_lang::system_program::ID,
        },
        crate::instruction::Deposit {
            amount: 1_000_000_000,
        },
    );

    let tx = Transaction::new(
        &[&vctx.user],
        Message::new(&[ix], Some(&vctx.user.pubkey())),
        vctx.svm.latest_blockhash(),
    );

    vctx.svm.send_transaction(tx)?;
    Ok(())
}

fn withdraw(vctx: &mut VaultTestContext) -> Result<(), FailedTransactionMetadata> {
    let ix = build_instruction(
        crate::accounts::Withdraw {
            owner: to_pubkey(vctx.user.pubkey()),
            mint: to_pubkey(vctx.mint),
            vault_state: vctx.vault_state,
            vault_token_acc: to_pubkey(vctx.vault_token_account),
            owner_token_acc: to_pubkey(vctx.user_token_acc),
            token_program: anchor_spl::token::ID,
            system_program: anchor_lang::system_program::ID,
        },
        crate::instruction::Withdraw {
            amount: 500_000_000,
        },
    );

    let tx = Transaction::new(
        &[&vctx.user],
        Message::new(&[ix], Some(&vctx.user.pubkey())),
        vctx.svm.latest_blockhash(),
    );

    vctx.svm.send_transaction(tx)?;
    Ok(())
}

fn print_ctx(ctx: &VaultTestContext) {
    let Ok(user_token_acc) =
        get_spl_account::<spl_token::state::Account>(&ctx.svm, &ctx.user_token_acc)
    else {
        println!("Failed to fetch user token account");
        return;
    };
    let Ok(vault_token_acc) =
        get_spl_account::<spl_token::state::Account>(&ctx.svm, &ctx.vault_token_account)
    else {
        println!("Failed to fetch vault token account, perhaps it hasn't been created yet");
        return;
    };

    println!("User token account balance: {}", user_token_acc.amount);
    println!("Vault token account balance: {}", vault_token_acc.amount);
}

#[test]
fn vault() {
    let mut test_ctx = setup();

    initialize(&mut test_ctx).expect("Initialization failed");
    println!("after initialize");
    print_ctx(&test_ctx);
    deposit(&mut test_ctx).expect("Deposit failed");
    println!("after deposit");
    print_ctx(&test_ctx);
    withdraw(&mut test_ctx).expect("Withdraw failed");
    println!("after withdraw");
    print_ctx(&test_ctx);
}
