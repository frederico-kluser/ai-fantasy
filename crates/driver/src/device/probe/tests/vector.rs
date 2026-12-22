use super::*;

fn case(count: u32, block: u32) -> Vector {
    Vector::new(count, block).unwrap()
}

fn row(bytes: &[u8], index: usize) -> [u32; 4] {
    let start = 64 + index * 16;
    std::array::from_fn(|i| {
        let pos = start + i * 4;
        u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap())
    })
}

#[test]
fn given_a_single_item_when_encoded_then_guard_input_output_and_writer_match_the_fixed_vector() {
    let v = case(1, 64);
    assert_eq!(
        row(&v.expected(), 0),
        [0, 0x0e68_b5d3, 0x0108_0000, 0xb9cf_2642]
    );
    assert_eq!(
        row(&v.input(), 0),
        [0, !0x0e68_b5d3, !0x0108_0000, 0xb9cf_2642]
    );
}

#[test]
fn given_extreme_words_when_rotated_then_each_wrap_is_explicit() {
    let v = case(1025, 64).expected();
    assert_eq!(&row(&v, 1)[..2], &[u32::MAX, 0x0e68_b4d3]);
    assert_eq!(&row(&v, 2)[..2], &[0x8000_0000, 0x0e68_aa93]);
    assert_eq!(&row(&v, 3)[..2], &[0x55aa_55aa, 0x8eeb_2a50]);
    assert_eq!(&row(&v, 4)[..2], &[0x9e2d_7feb, 0x55a8_882c]);
}

#[test]
fn given_a_partial_final_block_when_checked_then_launch_size_and_last_writer_are_exact() {
    let v = case(1025, 64);
    let bytes = v.expected();
    assert_eq!(bytes.len(), 16528);
    assert_eq!(
        &row(&bytes, 63)[..3],
        &[0x2946_6110, 0x30fa_fd1d, 0x1108_003f]
    );
    assert_eq!(
        &row(&bytes, 64)[..3],
        &[0xd6a1_aeaf, 0x3bf1_4c11, 0x1108_0100]
    );
    assert_eq!(
        &row(&bytes, 1024)[..3],
        &[0x5e6c_baef, 0xeb4d_0c4d, 0x1108_1000]
    );
    assert_eq!(v.verify(&bytes), Ok(()));
}

#[test]
fn given_a_wrong_dispatch_width_when_the_arithmetic_matches_then_the_first_owner_fails() {
    let bytes = case(33, 64).expected();
    assert_eq!(case(33, 256).verify(&bytes), Err(Difference::Owner(74)));
}

#[test]
fn given_corrupted_dispatch_bytes_when_checked_then_the_entire_frame_is_covered() {
    let v = case(33, 128);
    let mut data = v.expected();
    let rejected = (0..data.len())
        .filter(|at| {
            data[*at] ^= 1;
            let result = v.verify(&data);
            data[*at] ^= 1;
            result.is_err()
        })
        .count();
    assert_eq!(rejected, 656);
    assert_eq!(v.verify(&data[..655]), Err(Difference::Size));
    assert_eq!(v.verify(&v.input()), Err(Difference::Field(68)));
}

#[test]
fn given_an_empty_vector_when_checked_then_no_output_or_injection_is_possible() {
    let empty = case(0, 128);
    assert_eq!(empty.input(), Vec::<u8>::new());
    assert_eq!(empty.verify(&[]), Ok(()));
    assert_eq!(empty.with_sync_fault(), Err(Invalid::Command));
}

#[test]
fn given_dispatch_overflow_when_constructed_then_the_first_excess_and_wrapped_counts_are_refused() {
    assert_eq!(Vector::new(1026, 64), Err(Invalid::Count));
    assert_eq!(Vector::new(u32::MAX, 64), Err(Invalid::Count));
    assert_eq!(Vector::new(33, 0), Err(Invalid::Block));
    assert_eq!(Vector::new(33, 32), Err(Invalid::Block));
}

#[test]
fn given_dispatch_geometry_when_planned_then_the_exact_grid_is_bounded() {
    assert_eq!(Job::Dispatch(case(1025, 64)).grid(), 17);
    assert_eq!(Job::Dispatch(case(1025, 128)).grid(), 9);
    assert_eq!(Job::Dispatch(case(1025, 256)).grid(), 5);
    assert_eq!(Job::Dispatch(case(0, 256)).grid(), 0);
    assert_eq!(Job::Dispatch(case(64, 64)).grid(), 1);
    assert_eq!(Job::Load.grid(), 0);
}

#[test]
fn given_a_sync_control_when_piped_then_the_request_keeps_its_entry_and_control() {
    let job = Job::Dispatch(case(1025, 128).with_sync_fault().unwrap());
    let mut bytes = Vec::new();
    job.send(&mut bytes).unwrap();
    assert_eq!(bytes.len(), 20);
    assert_eq!(Job::receive(bytes.as_slice()), Ok(job));
    assert_eq!(job.entry().to_bytes(), b"hc_dispatch_v1");
    assert_eq!(job.size(), 16528);
    assert!(job.inject_sync());
}

#[test]
fn given_an_unknown_dispatch_flag_when_decoding_then_no_other_kernel_is_selected() {
    assert_eq!(Job::decode([1, 2, 1, 128, 2]), Err(Invalid::Command));
    assert_eq!(Job::decode([1, 2, 0, 64, 1]), Err(Invalid::Command));
    assert_eq!(Job::decode([1, 2, 1026, 256, 0]), Err(Invalid::Count));
    assert_eq!(
        Job::decode([1, 2, 1, 128, 0]),
        Ok(Job::Dispatch(case(1, 128)))
    );
}

#[test]
fn given_missing_resource_evidence_when_the_bytes_match_then_the_job_cannot_succeed() {
    let vector = case(1, 128);
    let bytes = vector.expected();
    let job = Job::Dispatch(vector);
    let mut p = Progress {
        free: 5 << 30,
        submitted: true,
        confirmed: true,
        created: 63,
        closed: 63,
        ..Progress::default()
    };
    assert_eq!(job.verify(&bytes, &p), Ok(()));
    p.closed = 55;
    assert_eq!(job.verify(&bytes, &p), Err(Difference::Completion));
    p.created = 55;
    assert_eq!(job.verify(&bytes, &p), Err(Difference::Completion));
    assert_eq!(
        Job::Load.verify(&[], &Progress::default()),
        Err(Difference::Completion)
    );
}

#[test]
fn given_a_fault_control_when_a_worker_returns_positive_bytes_then_the_supervisor_refuses() {
    let vector = case(1, 128).with_sync_fault().unwrap();
    let p = Progress {
        free: 5 << 30,
        submitted: true,
        confirmed: true,
        created: 63,
        closed: 63,
        ..Progress::default()
    };
    assert_eq!(
        Job::Dispatch(vector).verify(&vector.expected(), &p),
        Err(Difference::Completion)
    );
}
