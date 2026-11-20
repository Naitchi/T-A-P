// TODO bon a revoir elle est pas trop solide mais elle va faire le taff pour l'instant

pub fn parse_res(res: &str) -> Result<String, (String, String)> {
    if let Some(data) = res.strip_prefix("OK ") {
        Ok(data.to_string())
    } else if res.starts_with("ERR ") {
        let err_code = &res[4..7];
        let error = &res[8..];
        Err((err_code.to_string(), error.to_string()))
    } else if let Some(data) = res.strip_prefix("EVT ") {
        Ok(data.to_string())
    } else {
        Err((
            "500".to_string(),
            "Message from server is not an error nor an ok nor an event please investigate."
                .to_string(),
        ))
    }
}
