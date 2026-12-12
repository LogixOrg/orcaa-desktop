#[cfg(any(test, all(windows, not(legacy_win7))))]
mod document {
    use serde::{de, Deserialize, Deserializer};
    use serde_json::value::RawValue;
    use std::{collections::HashSet, fmt};

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Invoice<'a> {
        pub internal_id: &'a str,
        pub document_type: &'a str,
        pub document_type_version: &'a str,
        pub issuer: Party<'a>,
        pub receiver: Party<'a>,
        pub total_amount: &'a RawValue,
        pub invoice_lines: Vec<&'a RawValue>,
    }

    #[derive(Deserialize)]
    pub struct Party<'a> {
        #[serde(rename = "type")]
        pub kind: &'a str,
        pub id: &'a str,
    }

    #[derive(Deserialize)]
    pub struct Fields<'a>(
        #[serde(borrow, deserialize_with = "fields")] Vec<(String, &'a RawValue)>,
    );

    fn fields<'de: 'a, 'a, D>(deserializer: D) -> Result<Vec<(String, &'a RawValue)>, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FieldsVisitor;
        impl<'de> de::Visitor<'de> for FieldsVisitor {
            type Value = Vec<(String, &'de RawValue)>;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("an ETA JSON object")
            }

            fn visit_map<M: de::MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut entries = Vec::new();
                let mut seen = HashSet::new();
                while let Some((name, value)) = map.next_entry::<String, &RawValue>()? {
                    let key = name.to_ascii_uppercase();
                    if key.is_empty()
                        || !key.bytes().all(|ch| ch.is_ascii_alphanumeric())
                        || !seen.insert(key.clone())
                    {
                        return Err(de::Error::custom("invalid ETA field"));
                    }
                    entries.push((key, value));
                }
                Ok(entries)
            }
        }
        deserializer.deserialize_map(FieldsVisitor)
    }

    pub fn read(unsigned: &str) -> Result<(Invoice<'_>, String), &'static str> {
        if unsigned.len() > 131_072 || !unsigned.starts_with('{') {
            return Err("invalid_document");
        }
        let invoice: Invoice = serde_json::from_str(unsigned).map_err(|_| "invalid_document")?;
        let id_valid = |id: &str| id.len() == 9 && id.bytes().all(|ch| ch.is_ascii_digit());
        let number_valid = !invoice.internal_id.is_empty()
            && invoice.internal_id.len() <= 80
            && invoice
                .internal_id
                .bytes()
                .all(|ch| ch.is_ascii_alphanumeric() || b"/-_".contains(&ch));
        let amount = invoice.total_amount.get();
        if !number_valid
            || invoice.document_type_version != "1.0"
            || !matches!(invoice.document_type, "i" | "c" | "d")
            || invoice.issuer.kind != "B"
            || invoice.receiver.kind != "B"
            || !id_valid(invoice.issuer.id)
            || !id_valid(invoice.receiver.id)
            || invoice.invoice_lines.is_empty()
            || amount.len() > 24
            || !amount.bytes().all(|ch| ch.is_ascii_digit() || ch == b'.')
            || amount.parse::<f64>().is_err()
        {
            return Err("invalid_document");
        }
        let mut canonical = String::with_capacity(unsigned.len());
        serialize(unsigned, "", 0, &mut canonical)?;
        Ok((invoice, canonical))
    }

    fn serialize(
        value: &str,
        key: &str,
        depth: usize,
        result: &mut String,
    ) -> Result<(), &'static str> {
        if depth > 30 || result.len() > 512_000 {
            return Err("invalid_document");
        }
        if value.starts_with('{') {
            let Fields(fields) = serde_json::from_str(value).map_err(|_| "invalid_document")?;
            for (field, raw) in fields {
                if field == "SIGNATURES" {
                    return Err("invalid_document");
                }
                append_field(&field, result);
                serialize(raw.get(), &field, depth + 1, result)?;
            }
        } else if value.starts_with('[') {
            let items: Vec<&RawValue> =
                serde_json::from_str(value).map_err(|_| "invalid_document")?;
            for raw in items {
                append_field(key, result);
                serialize(raw.get(), key, depth + 1, result)?;
            }
        } else if value.starts_with('"') {
            result.push_str(value);
        } else {
            append_field(value, result);
        }
        Ok(())
    }

    fn append_field(value: &str, result: &mut String) {
        result.push('"');
        result.push_str(value);
        result.push('"');
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INVOICE: &str = r#"{"internalId":"INV-1","documentType":"i","documentTypeVersion":"1.0","issuer":{"type":"B","id":"123456789"},"receiver":{"type":"B","id":"987654321"},"totalAmount":5.50,"invoiceLines":[{"description":"قماش \/ قص","quantity":1.00000}]}"#;

        #[test]
        fn matches_eta_serialization_without_changing_numbers_or_escapes() {
            let (invoice, canonical) = read(INVOICE).unwrap();
            assert_eq!(invoice.total_amount.get(), "5.50");
            assert_eq!(
                canonical,
                r#""INTERNALID""INV-1""DOCUMENTTYPE""i""DOCUMENTTYPEVERSION""1.0""ISSUER""TYPE""B""ID""123456789""RECEIVER""TYPE""B""ID""987654321""TOTALAMOUNT""5.50""INVOICELINES""INVOICELINES""DESCRIPTION""قماش \/ قص""QUANTITY""1.00000""#
            );
        }

        #[test]
        fn rejects_duplicate_keys_existing_signatures_and_prompt_injection() {
            for replacement in [
                r#""totalAmount":5.50,"TotalAmount":1.0"#,
                r#""totalAmount":5.50,"signatures":[]"#,
            ] {
                assert!(read(&INVOICE.replace(r#""totalAmount":5.50"#, replacement)).is_err());
            }
            assert!(read(&INVOICE.replace("INV-1", r#"INV-1\nSign something else"#)).is_err());
        }
    }
}

#[tauri::command]
pub fn shell_eta_signing_supported(window: tauri::WebviewWindow) -> bool {
    #[cfg(all(windows, not(legacy_win7)))]
    return windows::supported(&window);
    #[cfg(not(all(windows, not(legacy_win7))))]
    {
        let _ = window;
        false
    }
}

#[tauri::command]
pub async fn shell_eta_sign(
    window: tauri::WebviewWindow,
    unsigned_payload: String,
    certificate_digest: String,
    environment: String,
) -> Result<String, &'static str> {
    #[cfg(all(windows, not(legacy_win7)))]
    {
        if !windows::supported(&window) {
            return Err("unavailable");
        }
        tauri::async_runtime::spawn_blocking(move || {
            windows::sign(
                &window,
                &unsigned_payload,
                &certificate_digest,
                &environment,
            )
        })
        .await
        .map_err(|_| "unavailable")?
    }
    #[cfg(not(all(windows, not(legacy_win7))))]
    {
        let _ = (window, unsigned_payload, certificate_digest, environment);
        Err("unavailable")
    }
}

#[cfg(all(windows, not(legacy_win7)))]
mod windows {
    use super::document;
    use base64::{engine::general_purpose::STANDARD, Engine};
    use std::{
        io::{Read, Write},
        os::windows::process::CommandExt,
        path::PathBuf,
        process::{Command, Stdio},
        sync::Mutex,
        thread,
        time::{Duration, Instant},
    };
    use tauri::WebviewWindow;
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

    static ACTIVE_TOKEN: Mutex<()> = Mutex::new(());
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const SIGNER: &str = include_str!("eta_token_signer.ps1");

    fn powershell() -> Option<PathBuf> {
        let program = PathBuf::from(std::env::var_os("SystemRoot")?)
            .join("System32\\WindowsPowerShell\\v1.0\\powershell.exe");
        program.is_file().then_some(program)
    }

    pub fn supported(window: &WebviewWindow) -> bool {
        window.label() == "main"
            && window.url().is_ok_and(|url| {
                crate::is_orcaa_host(&url)
                    && url.scheme() == "https"
                    && sales_document_route(url.path())
            })
            && powershell().is_some()
    }

    fn sales_document_route(path: &str) -> bool {
        let path = path.trim_end_matches('/');
        path == "/sales-documents"
            || path.strip_prefix("/sales-documents/").is_some_and(|id| {
                id.len() == 36 && id.bytes().all(|ch| ch.is_ascii_hexdigit() || ch == b'-')
            })
    }

    pub fn sign(
        window: &WebviewWindow,
        unsigned: &str,
        digest: &str,
        environment: &str,
    ) -> Result<String, &'static str> {
        if digest.len() != 64
            || !digest.bytes().all(|ch| ch.is_ascii_hexdigit())
            || !matches!(environment, "preprod" | "production")
        {
            return Err("invalid_document");
        }
        let (invoice, canonical) = document::read(unsigned)?;
        let program = powershell().ok_or("unavailable")?;
        let _active = ACTIVE_TOKEN.try_lock().map_err(|_| "busy")?;
        let strings = crate::i18n::Strings::detect("ORCAA".into());
        if !window
            .dialog()
            .message(strings.eta_sign_body(
                invoice.internal_id,
                invoice.issuer.id,
                invoice.receiver.id,
                invoice.total_amount.get(),
                environment == "production",
            ))
            .title(strings.eta_sign_title())
            .parent(window)
            .buttons(MessageDialogButtons::OkCancel)
            .blocking_show()
        {
            return Err("cancelled");
        }
        if !supported(window) {
            return Err("unavailable");
        }

        let input = serde_json::to_vec(
            &serde_json::json!({"fingerprint": digest, "canonical": STANDARD.encode(canonical)}),
        )
        .map_err(|_| "unavailable")?;
        let command = STANDARD.encode(
            SIGNER
                .encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<_>>(),
        );
        let mut child = Command::new(program)
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-EncodedCommand",
                &command,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "unavailable")?;
        let mut stdin = child.stdin.take().ok_or("unavailable")?;
        let output = child.stdout.take().ok_or("unavailable")?;
        let writer = thread::spawn(move || stdin.write_all(&input));
        let reader = thread::spawn(move || {
            let mut signature = String::new();
            output.take(50_001).read_to_string(&mut signature)?;
            Ok::<_, std::io::Error>(signature)
        });
        let deadline = Instant::now() + Duration::from_secs(120);
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(150)),
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("token_failed");
                }
            }
        };
        if !status.success() {
            return Err(if status.code() == Some(2) {
                "token_unavailable"
            } else {
                "token_failed"
            });
        }
        writer
            .join()
            .map_err(|_| "token_failed")?
            .map_err(|_| "token_failed")?;
        let signature = reader
            .join()
            .map_err(|_| "token_failed")?
            .map_err(|_| "token_failed")?;
        if !(128..=50_000).contains(&signature.len()) || STANDARD.decode(&signature).is_err() {
            return Err("token_failed");
        }
        Ok(signature)
    }
}
