//! Synthetic, in-memory records for the post-RIG physical protocols.
use super::{Check, Link, Native, Proof};

const METAL: &str = "metal-apple-m1";
const CUDA: &str = "cuda-rtx-4070-laptop";

fn link() -> Link {
    Link {
        path: "docs/evaluation/2026-12-30-vrm-08-gpu.md".into(),
        number: "123".into(),
    }
}

fn report(profile: &str) -> String {
    let hash = "a".repeat(40);
    let module = "b".repeat(64);
    format!(
        "```text\nreceipt=1\nid=VRM-08\nprotocol=3\ncontract=0096\npr=123\nbase={hash}\n\
         revision={hash}\ntree={hash}\nprofile={profile}\nmodule={module}\n\
         attachment=docs/evaluation/2026-12-30-vrm-08-gpu.txt\nblob={hash}\n\
         T1=1/1\nT2=1/1\nT3=1/1\nnegative=2/2\nA1=T1\nA2=T2\nA3=T3\ndecision=pass\n```"
    )
}

fn attachment(profile: &str) -> String {
    let revision = "a".repeat(40);
    let module = "b".repeat(64);
    format!(
        "id=VRM-08\nrevision={revision}\nmodule={module}\nprofile={profile}\n\
         T1.1=pass first\nT2.1=pass second\nT3.1=pass third\n\
         negative.1=pass missing owner\nnegative.2=pass duplicate owner\n"
    )
}

fn inspect(text: &str, raw: &str) -> Check<Proof> {
    let proof = Proof::parse("VRM-08", &link(), text)?;
    proof.verify("VRM-08", raw)?;
    Ok(proof)
}

#[test]
fn given_complete_native_receipts_when_verifying_then_accept_each_matching_profile() {
    let metal = inspect(&report(METAL), &attachment(METAL)).unwrap();
    let cuda = inspect(&report(CUDA), &attachment(CUDA)).unwrap();
    assert_eq!(metal.native, Some(Native::Metal));
    assert_eq!(cuda.native, Some(Native::Cuda));
}

#[test]
fn given_a_swapped_or_absent_attachment_profile_when_verifying_then_reject() {
    assert!(inspect(&report(METAL), &attachment(CUDA)).is_err());
    assert!(inspect(&report(CUDA), &attachment(METAL)).is_err());
    let absent = attachment(METAL).replace("profile=metal-apple-m1\n", "");
    assert!(inspect(&report(METAL), &absent).is_err());
}

#[test]
fn given_unreviewed_v3_profiles_when_both_records_agree_then_still_reject() {
    let check = |name| inspect(&report(name), &attachment(name)).is_err();
    assert!(check("rtx-4070-laptop"));
    assert!(check("PantheonSim/0.2.3"));
    assert!(check("metal-apple-m2"));
    assert!(check("cuda-local"));
}

#[test]
fn given_a_mismatched_contract_or_protocol_when_reading_a_native_record_then_reject() {
    let text = report(METAL);
    let raw = attachment(METAL);
    assert!(inspect(&text.replace("0096", "0090"), &raw).is_err());
    assert!(inspect(&text.replace("protocol=3", "protocol=2"), &raw).is_err());
    assert!(inspect(&text.replace("pass", "checked"), &raw).is_err());
    assert!(inspect(&text.replace("receipt=1", "functional=1"), &raw).is_err());
}

#[test]
fn given_a_v3_receipt_when_attached_to_rig_or_a_simulation_then_reject() {
    let legacy = report(METAL)
        .replace("VRM-08", "RIG-08")
        .replace("vrm-08", "rig-08");
    let mut source = link();
    source.path = source.path.replace("vrm-08", "rig-08");
    assert!(Proof::parse("RIG-08", &source, &legacy).is_err());
    let mut source = link();
    source.path = source.path.replace("-gpu.", "-sim.");
    let physical = report(METAL).replace("-gpu.", "-sim.");
    assert!(Proof::parse("VRM-08", &source, &physical).is_err());
}

#[test]
fn given_controls_out_of_order_missing_or_repeated_when_parsing_then_reject() {
    let text = report(CUDA);
    let raw = attachment(CUDA);
    let wrong = |s: &str| inspect(&text.replace("negative=2/2\n", s), &raw).is_err();
    assert!(wrong(""));
    assert!(wrong("negative=2/2\nnegative=2/2\n"));
    assert!(wrong("negative=0/0\n"));
    assert!(wrong("negative=1/2\n"));
    assert!(wrong("negative=02/02\n"));
    let swapped = text.replace("T3=1/1\nnegative=2/2", "negative=2/2\nT3=1/1");
    assert!(inspect(&swapped, &raw).is_err());
}

#[test]
fn given_incomplete_cases_or_criteria_when_issuing_a_receipt_then_reject() {
    let text = report(CUDA);
    let raw = attachment(CUDA);
    assert!(inspect(&text.replace("T1=1/1", "T1=0/1"), &raw).is_err());
    assert!(inspect(&text.replace("A2=T2\n", ""), &raw).is_err());
    assert!(inspect(&text.replace("A3=T3", "A3=T2"), &raw).is_err());
    assert!(inspect(&text.replace("A3=T3", "A3=T3,T3"), &raw).is_err());
    assert!(inspect(&text.replace("A3=T3", "A3=negative"), &raw).is_err());
}

#[test]
fn given_an_invalid_control_matrix_when_verifying_the_attachment_then_reject() {
    let text = report(METAL);
    let raw = attachment(METAL);
    let wrong =
        |s: &str| inspect(&text, &raw.replace("negative.2=pass duplicate owner", s)).is_err();
    assert!(wrong(""));
    assert!(wrong("negative.2=fail missed"));
    assert!(wrong("negative.2=pass   "));
    assert!(wrong("negative.1=pass repeated"));
    assert!(wrong("negative.3=pass skipped"));
    assert!(wrong("negative.2=pass ok\nnegative.2=pass extra"));
    assert!(wrong("negative.2=pass ok\nprofile=metal-apple-m1"));
}

#[test]
fn given_a_v2_gpu_receipt_when_the_matrix_ends_at_t3_then_preserve_the_old_contract() {
    let name = "rtx-4070-laptop";
    let text = report(name)
        .replace("protocol=3", "protocol=2")
        .replace("0096", "0090")
        .replace("negative=2/2\n", "");
    let full = attachment(name);
    let (raw, _) = full.split_once("negative.1").unwrap();
    assert_eq!(inspect(&text, raw).unwrap().native, None);
    assert!(inspect(&text, &full).is_err());
    assert!(inspect(&text.replace(name, CUDA), &raw.replace(name, CUDA)).is_err());
}

#[test]
fn given_native_evidence_when_the_caller_relabels_both_id_and_attachment_then_reject() {
    let text = report(CUDA);
    let proof = Proof::parse("VRM-08", &link(), &text).unwrap();
    let wrong = attachment(CUDA).replace("id=VRM-08", "id=DET-01");
    assert!(proof.verify("VRM-08", &wrong).is_err());
    assert!(proof.verify("DET-01", &wrong).is_err());
}

#[test]
fn given_a_simulator_matrix_when_the_report_upgrades_only_its_protocol_then_reject() {
    let mut source = link();
    source.path = source.path.replace("-gpu.", "-sim.");
    let functional = report("PantheonSim/0.2.3")
        .replace("receipt=1", "functional=1")
        .replace("-gpu.", "-sim.")
        .replace(
            "A1=T1\nA2=T2\nA3=T3\ndecision=pass",
            "rtx=T3 peak\ndecision=checked",
        );
    assert!(Proof::parse("VRM-08", &source, &functional).is_err());
    let previous = functional
        .replace("protocol=3", "protocol=2")
        .replace("0096", "0090");
    let proof = Proof::parse("VRM-08", &source, &previous).unwrap();
    assert_eq!(proof.native, None);
    assert!(
        proof
            .verify("VRM-08", &attachment("PantheonSim/0.2.3"))
            .is_ok()
    );
}
