use mail_page::{
    Lost,
    wire::{COMMIT, Operation},
};
use phone_feature::{Call, Failure, TapEnd};
use phone_wire::services::{CEREBELLUM, PLEXUS};
use serde_json::{Value, json, value::RawValue};

/// All Mail operations that make changes, not questions or watches.
pub const CHANGES: &[(&str, &str)] = &[
    (COMMIT.part, COMMIT.name),
    (CEREBELLUM, "mail.gap_seen"),
    (PLEXUS, "mail.gap_seen"),
];

/// The driver writes the method envelope; give it just the original parameter value.
pub fn call(operation: Operation, body: &str) -> Option<Call> {
    #[derive(serde::Deserialize)]
    struct Request<'a> {
        method: &'a str,
        #[serde(borrow)]
        params: &'a RawValue,
    }
    let body: Request<'_> = serde_json::from_str(body).ok()?;
    (body.method == operation.name).then(|| Call {
        service: operation.part,
        operation: operation.name,
        params: body.params.get().into(),
    })
}

/// Restore the refusal envelope stripped by the driver, without logging its text or detail.
fn refused(code: String, detail: Option<Vec<u8>>, message: Option<String>) -> Vec<u8> {
    let detail = detail
        .as_deref()
        .and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok());
    json!({"error": {"code": code, "message": message.unwrap_or_default(), "detail": detail}})
        .to_string()
        .into_bytes()
}

/// Put a question's result in the form the shared decoder reads.
pub fn answer(result: Result<Vec<u8>, Failure>) -> Result<Vec<u8>, Lost> {
    match result {
        Ok(bytes) => Ok(bytes),
        Err(Failure::Refused {
            code,
            detail,
            message,
        }) => Ok(refused(code, detail, message)),
        Err(Failure::NotSent) => Err(Lost::NotSent),
        Err(Failure::Lost | Failure::TooSlow | Failure::NotThere(_)) => Err(Lost::MayHaveArrived),
    }
}

/// A cancelled or unwritten tap never reached the computer.
pub fn tapped(result: TapEnd) -> Result<Vec<u8>, Lost> {
    match result {
        TapEnd::Done(bytes) => Ok(bytes),
        TapEnd::Refused {
            code,
            detail,
            message,
        } => Ok(refused(code, detail, message)),
        TapEnd::NotSent | TapEnd::NotStored { .. } => Err(Lost::NotSent),
        TapEnd::MayHaveRun => Err(Lost::MayHaveArrived),
    }
}
