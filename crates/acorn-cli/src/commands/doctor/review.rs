//! Exact-plan review and stale-plan refusal for existing registered host repair recipes.
use super::{fix, Duration, HostVerifier, IntoFixes, Records};
use crate::io::write_stdout;
use color_eyre::eyre::{eyre, Report, Result};
use data_encoding::HEXLOWER;
use ring::digest::{digest, SHA256};
use serde_json::{json, Value};
use std::env;

fn plans() -> Result<Vec<(String, String, fix::Plan, Value)>> {
    let references = Records::diagnose_host().findings_in(["software"]).fix_references();
    let report = fix::Provider::provide(&fix::HostProvider, &references);
    report
        .fixes()
        .into_iter()
        .filter(|fix| fix.status == fix::FixStatus::Proposed)
        .map(|fix| {
            let approvals = vec![fix::Approval::from(fix)];
            fix::Plan::from_fixes(core::slice::from_ref(fix), fix::Policy::confirmed(approvals, false)).and_then(|plan| {
                let review = json!({"fix":fix,"commands":plan.preview()});
                serde_json::to_vec(&review).map_err(Report::new).map(|bytes| {
                    let checksum = HEXLOWER.encode(digest(&SHA256, &bytes).as_ref());
                    (fix.id.clone(), checksum, plan, review)
                })
            })
        })
        .collect()
}
/// Preview fixed host repair recipes, or apply exactly one digest-matched reviewed plan.
///
/// Preview only diagnoses the host. Applying a recipe requires online mode and both identifiers.
pub(crate) fn run(id: Option<&str>, reviewed_digest: Option<&str>, offline: bool) -> Result<()> {
    plans().and_then(|plans| {
        match (id, reviewed_digest) {
            | (None, None) => Ok(json!({"version":1,"plans":plans.into_iter().map(|(id,sha256,_,review)|json!({"id":id,"sha256":sha256,"review":review})).collect::<Vec<_>>()})),
            | (Some(_), Some(_)) if offline => Err(eyre!("Host repair recipes may require network access; reviewed apply is unavailable offline")),
            | (Some(id), Some(reviewed_digest)) => plans.into_iter().find(|(candidate,_,_,_)|candidate==id)
                .ok_or_else(||eyre!("The reviewed repair is no longer available; preview current diagnostics again"))
                .and_then(|(_,checksum,plan,_)| {
                    if checksum != reviewed_digest { Err(eyre!("The host or repair plan changed; preview and approve it again")) }
                    else { env::current_dir().map_err(Report::new).and_then(|root| {
                        plan.execute(&root,&fix::CommandRunner::new(Duration::from_secs(120)),HostVerifier)
                            .map(|_|json!({"id":id,"sha256":checksum,"verified":true,"message":"The reviewed host repair completed and its prerequisite check passed."}))
                    }) }
                }),
            | _ => Err(eyre!("Reviewed repair requires both its identifier and SHA-256 digest")),
        }
    }).and_then(|value|serde_json::to_string_pretty(&value).map_err(Report::new))
        .map(|value|write_stdout(format!("{value}\n")))
}
