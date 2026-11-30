use anchor_lang::{
    prelude::{Clock, Pubkey},
    solana_program::instruction::Instruction,
    AccountDeserialize, InstructionData, ToAccountMetas,
};
use anchor_spl::{associated_token::get_associated_token_address, token::TokenAccount};
use escrow::{structs::Holder, ID};
use litesvm::LiteSVM;
use litesvm_token::{CreateAssociatedTokenAccount, CreateMint, MintTo};
use solana_keypair::Keypair;
use solana_signer::Signer;
use solana_transaction::Transaction;

struct EscrowTest {
    svm: LiteSVM,
    payer: Keypair,
    sender: Keypair,
    receiver: Keypair,
    sender_mint: Pubkey,
    receiver_mint: Pubkey,
    sender_atas: Pubkey,
    receiver_atar: Pubkey,
    holder_pda: Pubkey,
    holder_atas: Pubkey,
    created_at: i64,
}

fn initialize_escrow() -> EscrowTest {
    let mut svm = LiteSVM::new();

    // Creating payer for transaction fees and test token accounts
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();

    // Creating sender and the token account for the offered tokens
    let sender = Keypair::new();
    svm.airdrop(&sender.pubkey(), 1_000_000_000).unwrap();
    let sender_mint = CreateMint::new(&mut svm, &payer)
        .authority(&sender.pubkey())
        .send()
        .expect("Cannot create sender mint");
    let sender_atas = CreateAssociatedTokenAccount::new(&mut svm, &payer, &sender_mint)
        .owner(&sender.pubkey())
        .send()
        .expect("Cannot create sender ATA");

    // Creating receiver and the token account for the requested tokens
    let receiver = Keypair::new();
    svm.airdrop(&receiver.pubkey(), 1_000_000_000).unwrap();
    let receiver_mint = CreateMint::new(&mut svm, &payer)
        .authority(&receiver.pubkey())
        .send()
        .expect("Cannot create receiver mint");
    let receiver_atar = CreateAssociatedTokenAccount::new(&mut svm, &payer, &receiver_mint)
        .owner(&receiver.pubkey())
        .send()
        .expect("Cannot create receiver ATA");

    MintTo::new(&mut svm, &payer, &sender_mint, &sender_atas, 1000)
        .owner(&sender)
        .send()
        .unwrap();
    MintTo::new(&mut svm, &payer, &receiver_mint, &receiver_atar, 1000)
        .owner(&receiver)
        .send()
        .unwrap();

    let program_path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/deploy/escrow.so");
    svm.add_program_from_file(ID, program_path)
        .expect("Cannot load escrow program");

    let holder_pda = Pubkey::find_program_address(
        &[
            escrow::constants::ESCROW_SEED,
            sender.pubkey().as_ref(),
            receiver.pubkey().as_ref(),
        ],
        &ID,
    )
    .0;
    let holder_atas = get_associated_token_address(&holder_pda, &sender_mint);

    let accounts = escrow::accounts::InitializeEscrow {
        sender: sender.pubkey(),
        receiver: receiver.pubkey(),
        holder: holder_pda,
        sender_atas,
        sender_mint,
        receiver_mint,
        holder_atas,
        system_program: anchor_lang::system_program::ID,
        token_program: anchor_spl::token::ID,
        associated_token_program: anchor_spl::associated_token::ID,
    };
    let instruction = Instruction {
        program_id: ID,
        accounts: accounts.to_account_metas(None),
        data: escrow::instruction::InitializeEscrow {
            sender_amount: 150,
            receiver_amount: 200,
        }
        .data(),
    };
    let created_at = svm.get_sysvar::<Clock>().unix_timestamp;
    let tx = Transaction::new_signed_with_payer(
        &[instruction],
        Some(&payer.pubkey()),
        &[&sender, &payer],
        svm.latest_blockhash(),
    );
    svm.send_transaction(tx).expect("Cannot initialize escrow");

    EscrowTest {
        svm,
        payer,
        sender,
        receiver,
        sender_mint,
        receiver_mint,
        sender_atas,
        receiver_atar,
        holder_pda,
        holder_atas,
        created_at,
    }
}

fn token_amount(svm: &LiteSVM, address: &Pubkey) -> u64 {
    let account = svm.get_account(address).expect("Token account not found");
    TokenAccount::try_deserialize(&mut account.data.as_slice())
        .expect("Cannot deserialize token account")
        .amount
}

#[test]
fn test_initialize_escrow() {
    let test = initialize_escrow();
    let holder = test
        .svm
        .get_account(&test.holder_pda)
        .expect("Holder not found");
    let state =
        Holder::try_deserialize(&mut holder.data.as_slice()).expect("Cannot deserialize Holder");

    assert_eq!(holder.owner, ID);
    assert_eq!(state.sender, test.sender.pubkey());
    assert_eq!(state.receiver, test.receiver.pubkey());
    assert_eq!(state.sender_token, test.sender_mint);
    assert_eq!(state.receiver_token, test.receiver_mint);
    assert_eq!(state.sender_amount, 150);
    assert_eq!(state.receiver_amount, 200);
    assert_eq!(state.expires_at, test.created_at + 24 * 60 * 60);

    assert_eq!(token_amount(&test.svm, &test.holder_atas), 150);
    assert_eq!(token_amount(&test.svm, &test.sender_atas), 850);
}

#[test]
fn test_accept_trade() {
    let mut test = initialize_escrow();
    let sender_atar = get_associated_token_address(&test.sender.pubkey(), &test.receiver_mint);
    let receiver_atas = get_associated_token_address(&test.receiver.pubkey(), &test.sender_mint);

    let accounts = escrow::accounts::AcceptTrade {
        receiver: test.receiver.pubkey(),
        sender: test.sender.pubkey(),
        sender_mint: test.sender_mint,
        receiver_mint: test.receiver_mint,
        sender_atar,
        holder: test.holder_pda,
        holder_atas: test.holder_atas,
        receiver_atas,
        receiver_atar: test.receiver_atar,
        system_program: anchor_lang::system_program::ID,
        token_program: anchor_spl::token::ID,
        associated_token_program: anchor_spl::associated_token::ID,
    };
    let instruction = Instruction {
        program_id: ID,
        accounts: accounts.to_account_metas(None),
        data: escrow::instruction::AcceptTrade {}.data(),
    };
    let tx = Transaction::new_signed_with_payer(
        &[instruction],
        Some(&test.payer.pubkey()),
        &[&test.receiver, &test.payer],
        test.svm.latest_blockhash(),
    );
    test.svm.send_transaction(tx).expect("Cannot accept trade");

    // Both participants received the agreed tokens
    assert_eq!(token_amount(&test.svm, &test.sender_atas), 850);
    assert_eq!(token_amount(&test.svm, &sender_atar), 200);
    assert_eq!(token_amount(&test.svm, &test.receiver_atar), 800);
    assert_eq!(token_amount(&test.svm, &receiver_atas), 150);
    assert!(test.svm.get_account(&test.holder_pda).is_none());
    assert!(test.svm.get_account(&test.holder_atas).is_none());
}

#[test]
fn test_reject_trade() {
    let mut test = initialize_escrow();
    let accounts = escrow::accounts::RejectTrade {
        sender: test.sender.pubkey(),
        receiver: test.receiver.pubkey(),
        holder: test.holder_pda,
        sender_mint: test.sender_mint,
        sender_atas: test.sender_atas,
        holder_atas: test.holder_atas,
        system_program: anchor_lang::system_program::ID,
        token_program: anchor_spl::token::ID,
        associated_token_program: anchor_spl::associated_token::ID,
    };
    let instruction = Instruction {
        program_id: ID,
        accounts: accounts.to_account_metas(None),
        data: escrow::instruction::RejectTrade {}.data(),
    };
    let tx = Transaction::new_signed_with_payer(
        &[instruction],
        Some(&test.payer.pubkey()),
        &[&test.receiver, &test.payer],
        test.svm.latest_blockhash(),
    );
    test.svm.send_transaction(tx).expect("Cannot reject trade");

    assert_eq!(token_amount(&test.svm, &test.sender_atas), 1000);
    assert_eq!(token_amount(&test.svm, &test.receiver_atar), 1000);
    assert!(test.svm.get_account(&test.holder_pda).is_none());
    assert!(test.svm.get_account(&test.holder_atas).is_none());
}

#[test]
fn test_cancel_expire_trade() {
    let mut test = initialize_escrow();
    let holder = test
        .svm
        .get_account(&test.holder_pda)
        .expect("Holder not found");
    let state =
        Holder::try_deserialize(&mut holder.data.as_slice()).expect("Cannot deserialize Holder");

    // Move VM time to the exact expiration boundary
    let mut clock = test.svm.get_sysvar::<Clock>();
    clock.unix_timestamp = state.expires_at;
    test.svm.set_sysvar(&clock);

    let accounts = escrow::accounts::CancelExpireTrade {
        sender: test.sender.pubkey(),
        receiver: test.receiver.pubkey(),
        holder: test.holder_pda,
        sender_mint: test.sender_mint,
        holder_atas: test.holder_atas,
        sender_atas: test.sender_atas,
        system_program: anchor_lang::system_program::ID,
        token_program: anchor_spl::token::ID,
        associated_token_program: anchor_spl::associated_token::ID,
    };
    let instruction = Instruction {
        program_id: ID,
        accounts: accounts.to_account_metas(None),
        data: escrow::instruction::CancelExpireTrade {}.data(),
    };
    let tx = Transaction::new_signed_with_payer(
        &[instruction],
        Some(&test.payer.pubkey()),
        &[&test.sender, &test.payer],
        test.svm.latest_blockhash(),
    );
    test.svm
        .send_transaction(tx)
        .expect("Cannot cancel expired trade");

    assert_eq!(token_amount(&test.svm, &test.sender_atas), 1000);
    assert_eq!(token_amount(&test.svm, &test.receiver_atar), 1000);
    assert!(test.svm.get_account(&test.holder_pda).is_none());
    assert!(test.svm.get_account(&test.holder_atas).is_none());
}
