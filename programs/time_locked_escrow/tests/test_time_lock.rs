use {
    anchor_lang::{prelude::Clock, prelude::Pubkey as AnchorPubkey, InstructionData, ToAccountMetas},
    anchor_lang::solana_program::{instruction::Instruction, system_program},
    litesvm::LiteSVM,
    solana_address::Address,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_pubkey::Pubkey,
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
    time_locked_escrow::{ESCROW_SEED, LOCK_DURATION_SECONDS},
};

fn anchor_pubkey(pk: Pubkey) -> AnchorPubkey {
    AnchorPubkey::from(pk.to_bytes())
}

fn solana_address(pk: Pubkey) -> Address {
    Address::from(pk.to_bytes())
}

fn escrow_pda(program_id: Pubkey, maker: Pubkey, seed: u64) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[ESCROW_SEED, maker.as_ref(), &seed.to_le_bytes()],
        &program_id,
    )
}

fn send_ix(
    svm: &mut LiteSVM,
    payer: &Keypair,
    instruction: Instruction,
) -> litesvm::types::TransactionResult {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[payer]).unwrap();
    svm.send_transaction(tx)
}

#[test]
fn cancel_fails_before_lock_expires() {
    let program_id = Pubkey::from(time_locked_escrow::id().to_bytes());
    let maker = Keypair::new();
    let seed = 42_u64;
    let amount = 500_000_000;

    let (escrow, _bump) = escrow_pda(program_id, maker.pubkey(), seed);

    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/time_locked_escrow.so");
    svm.add_program(solana_address(program_id), bytes).unwrap();
    svm.airdrop(&maker.pubkey(), 2_000_000_000).unwrap();

    let make_ix = Instruction::new_with_bytes(
        anchor_pubkey(program_id),
        &time_locked_escrow::instruction::Make { seed, amount }.data(),
        time_locked_escrow::accounts::Make {
            escrow: anchor_pubkey(escrow),
            maker: anchor_pubkey(maker.pubkey()),
            system_program: anchor_pubkey(Pubkey::from(system_program::ID.to_bytes())),
        }
        .to_account_metas(None),
    );
    send_ix(&mut svm, &maker, make_ix).expect("make should succeed");

    let cancel_ix = Instruction::new_with_bytes(
        anchor_pubkey(program_id),
        &time_locked_escrow::instruction::Cancel {}.data(),
        time_locked_escrow::accounts::Cancel {
            escrow: anchor_pubkey(escrow),
            maker: anchor_pubkey(maker.pubkey()),
        }
        .to_account_metas(None),
    );
    let err = send_ix(&mut svm, &maker, cancel_ix);
    assert!(err.is_err(), "cancel should fail during the lock period");
}

#[test]
fn cancel_succeeds_after_five_minutes() {
    let program_id = Pubkey::from(time_locked_escrow::id().to_bytes());
    let maker = Keypair::new();
    let seed = 7_u64;
    let amount = 500_000_000;

    let (escrow, _bump) = escrow_pda(program_id, maker.pubkey(), seed);

    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/time_locked_escrow.so");
    svm.add_program(solana_address(program_id), bytes).unwrap();
    svm.airdrop(&maker.pubkey(), 2_000_000_000).unwrap();

    let make_ix = Instruction::new_with_bytes(
        anchor_pubkey(program_id),
        &time_locked_escrow::instruction::Make { seed, amount }.data(),
        time_locked_escrow::accounts::Make {
            escrow: anchor_pubkey(escrow),
            maker: anchor_pubkey(maker.pubkey()),
            system_program: anchor_pubkey(Pubkey::from(system_program::ID.to_bytes())),
        }
        .to_account_metas(None),
    );
    send_ix(&mut svm, &maker, make_ix).expect("make should succeed");

    let mut clock = svm.get_sysvar::<Clock>();
    clock.unix_timestamp += LOCK_DURATION_SECONDS + 1;
    svm.set_sysvar(&clock);

    let maker_balance_before = svm
        .get_account(&solana_address(maker.pubkey()))
        .expect("maker account")
        .lamports;

    let cancel_ix = Instruction::new_with_bytes(
        anchor_pubkey(program_id),
        &time_locked_escrow::instruction::Cancel {}.data(),
        time_locked_escrow::accounts::Cancel {
            escrow: anchor_pubkey(escrow),
            maker: anchor_pubkey(maker.pubkey()),
        }
        .to_account_metas(None),
    );
    send_ix(&mut svm, &maker, cancel_ix).expect("cancel should succeed after lock");

    assert!(
        svm.get_account(&solana_address(escrow)).is_none(),
        "escrow account should be closed"
    );

    let maker_balance_after = svm
        .get_account(&solana_address(maker.pubkey()))
        .expect("maker account")
        .lamports;
    assert!(
        maker_balance_after > maker_balance_before,
        "maker should receive escrow lamports back"
    );
}
