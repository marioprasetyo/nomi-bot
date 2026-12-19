use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub const AUTH_SESSION_META_KEY: &str = "auth.session_v1";
pub const AUTH_LOCALE_META_KEY: &str = "auth.locale";
pub const OTP_LENGTH: usize = 6;
/// 15 minutes so right after sending, remaining whole minutes shows 14.
pub const OTP_TTL_MS: u64 = 15 * 60 * 1000;
/// 45 second resend cooldown matching the desktop auth design.
pub const OTP_RESEND_COOLDOWN_MS: u64 = 45 * 1000;

pub fn current_time_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthMode {
    Register,
    SignIn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthStep {
    EmailEntry,
    VerifyCode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthLocale {
    En,
    Id,
}

impl AuthLocale {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Id => "id",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "id" | "id-id" => Self::Id,
            _ => Self::En,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthProviderKind {
    EmailOtp,
    Google,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegalModalKind {
    Terms,
    Privacy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthSession {
    pub email: String,
    pub display_name: String,
    pub initials: String,
    pub provider: AuthProviderKind,
    pub authenticated_at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingOtpChallenge {
    pub email: String,
    pub code: String,
    pub issued_at_ms: u64,
    pub expires_at_ms: u64,
    pub resend_available_at_ms: u64,
}

#[derive(Debug, Clone, Copy)]
pub struct AuthCopy {
    pub lang_toggle: &'static str,
    pub register_title: &'static str,
    pub sign_in_title: &'static str,
    pub entry_subtitle: &'static str,
    pub google_button: &'static str,
    pub divider_or: &'static str,
    pub email_label: &'static str,
    pub email_placeholder: &'static str,
    pub register_cta: &'static str,
    pub sign_in_cta: &'static str,
    pub switch_to_sign_in: &'static str,
    pub switch_to_register: &'static str,
    pub verify_title: &'static str,
    pub spam_hint: &'static str,
    pub resend_ready: &'static str,
    pub change_email: &'static str,
    pub error_invalid_email: &'static str,
    pub error_wrong_code: &'static str,
    pub error_expired_code: &'static str,
    pub terms_label: &'static str,
    pub privacy_label: &'static str,
    pub terms_title: &'static str,
    pub terms_body: &'static str,
    pub privacy_title: &'static str,
    pub privacy_body: &'static str,
    pub close_label: &'static str,
    pub provider_email_label: &'static str,
    pub provider_google_label: &'static str,
    pub locale: AuthLocale,
}

impl AuthCopy {
    pub fn for_locale(locale: AuthLocale) -> Self {
        match locale {
            AuthLocale::En => Self {
                lang_toggle: "ID",
                register_title: "Create your Nomi account",
                sign_in_title: "Sign in to Nomi",
                entry_subtitle:
                    "We'll email you a 6-digit code to confirm it's you. No password needed.",
                google_button: "Continue with Google",
                divider_or: "or",
                email_label: "Email",
                email_placeholder: "e.g. budi@warungkopi.id",
                register_cta: "Create account",
                sign_in_cta: "Continue",
                switch_to_sign_in: "Have an account? Sign in",
                switch_to_register: "New to Nomi? Create account",
                verify_title: "Check your email",
                spam_hint: "Didn't get it? Check your spam folder.",
                resend_ready: "Resend code",
                change_email: "Change email",
                error_invalid_email: "Enter a valid email address.",
                error_wrong_code: "That code doesn't match. Check the 6 digits and try again.",
                error_expired_code: "That code expired. Request a new code below.",
                terms_label: "Terms",
                privacy_label: "Privacy Policy",
                terms_title: "Terms of Service",
                terms_body: "NomiBot runs local-first on your computer. Your agents, workflows, and workspace files remain under your control and follow the permissions you assign to each crew member. Only enable remote gateway pairing or external model providers that you trust.",
                privacy_title: "Privacy Policy",
                privacy_body: "Your sign-in session, conversations, memory store, and custom tools are saved locally in SQLite inside your ~/.nomibot folder. Local verification codes are generated on-device until a mail relay is configured, and no password is stored.",
                close_label: "Close",
                provider_email_label: "Email code",
                provider_google_label: "Google",
                locale: AuthLocale::En,
            },
            AuthLocale::Id => Self {
                lang_toggle: "EN",
                register_title: "Buat akun Nomi",
                sign_in_title: "Masuk ke Nomi",
                entry_subtitle:
                    "Kami akan mengirim kode 6 digit ke email Anda untuk konfirmasi. Tanpa kata sandi.",
                google_button: "Lanjutkan dengan Google",
                divider_or: "atau",
                email_label: "Email",
                email_placeholder: "cth. budi@warungkopi.id",
                register_cta: "Buat akun",
                sign_in_cta: "Lanjutkan",
                switch_to_sign_in: "Sudah punya akun? Masuk",
                switch_to_register: "Belum punya akun? Buat akun",
                verify_title: "Periksa email Anda",
                spam_hint: "Belum menerima? Periksa folder spam Anda.",
                resend_ready: "Kirim ulang kode",
                change_email: "Ganti email",
                error_invalid_email: "Masukkan alamat email yang valid.",
                error_wrong_code: "Kode tidak cocok. Periksa kembali 6 digit dan coba lagi.",
                error_expired_code: "Kode sudah kedaluwarsa. Minta kode baru di bawah.",
                terms_label: "Ketentuan",
                privacy_label: "Kebijakan Privasi",
                terms_title: "Ketentuan Layanan",
                terms_body: "NomiBot berjalan secara lokal di komputer Anda. Agen, alur kerja, dan file workspace tetap berada di bawah kendali Anda sesuai izin yang diberikan. Aktifkan pairing jarak jauh atau penyedia model eksternal yang Anda percaya.",
                privacy_title: "Kebijakan Privasi",
                privacy_body: "Sesi masuk, percakapan, memori, dan alat kustom disimpan secara lokal di SQLite dalam folder ~/.nomibot Anda. Kode verifikasi lokal dibuat di perangkat hingga relay email dikonfigurasi, dan tidak ada kata sandi yang disimpan.",
                close_label: "Tutup",
                provider_email_label: "Kode email",
                provider_google_label: "Google",
                locale: AuthLocale::Id,
            },
        }
    }

    pub fn title(self, mode: AuthMode) -> &'static str {
        match mode {
            AuthMode::Register => self.register_title,
            AuthMode::SignIn => self.sign_in_title,
        }
    }

    pub fn cta(self, mode: AuthMode) -> &'static str {
        match mode {
            AuthMode::Register => self.register_cta,
            AuthMode::SignIn => self.sign_in_cta,
        }
    }

    pub fn switch_mode_label(self, mode: AuthMode) -> &'static str {
        match mode {
            AuthMode::Register => self.switch_to_sign_in,
            AuthMode::SignIn => self.switch_to_register,
        }
    }

    pub fn verify_subtitle(self, email: &str, mins: u64) -> String {
        match self.locale {
            AuthLocale::En => {
                let unit = if mins == 1 { "minute" } else { "minutes" };
                format!("We sent a 6-digit code to {email}. It works for {mins} {unit}.")
            }
            AuthLocale::Id => {
                format!("Kami mengirim kode 6 digit ke {email}. Berlaku selama {mins} menit.")
            }
        }
    }

    pub fn resend_in(self, secs: u64) -> String {
        match self.locale {
            AuthLocale::En => format!("Resend in {secs}s"),
            AuthLocale::Id => format!("Kirim ulang dalam {secs}d"),
        }
    }

    pub fn code_sent_toast(self, code: &str) -> String {
        match self.locale {
            AuthLocale::En => format!("Local code: {code} (click to copy)"),
            AuthLocale::Id => format!("Kode lokal: {code} (klik untuk salin)"),
        }
    }

    pub fn code_copied_toast(self, code: &str) -> String {
        match self.locale {
            AuthLocale::En => format!("Copied code {code}"),
            AuthLocale::Id => format!("Kode {code} disalin"),
        }
    }

    pub fn resend_wait_error(self, secs: u64) -> String {
        match self.locale {
            AuthLocale::En => format!("Please wait {secs}s before requesting another code."),
            AuthLocale::Id => format!("Tunggu {secs}d sebelum meminta kode baru."),
        }
    }

    pub fn provider_label(self, provider: AuthProviderKind) -> &'static str {
        match provider {
            AuthProviderKind::EmailOtp => self.provider_email_label,
            AuthProviderKind::Google => self.provider_google_label,
        }
    }
}

pub struct AuthFlowState {
    pub session: Option<AuthSession>,
    pub mode: AuthMode,
    pub step: AuthStep,
    pub locale: AuthLocale,
    pub email: String,
    pub otp_digits: String,
    pub challenge: Option<PendingOtpChallenge>,
    pub error_message: Option<String>,
    pub legal_modal: Option<LegalModalKind>,
}

impl AuthFlowState {
    pub fn new(session: Option<AuthSession>, locale: AuthLocale) -> Self {
        Self {
            session,
            mode: AuthMode::Register,
            step: AuthStep::EmailEntry,
            locale,
            email: String::new(),
            otp_digits: String::new(),
            challenge: None,
            error_message: None,
            legal_modal: None,
        }
    }

    pub fn is_authenticated(&self) -> bool {
        self.session.is_some()
    }

    pub fn copy(&self) -> AuthCopy {
        AuthCopy::for_locale(self.locale)
    }

    pub fn validate_email(raw: &str) -> Result<String, ()> {
        let normalized = raw.trim().to_ascii_lowercase();
        if normalized.is_empty() || normalized.chars().any(char::is_whitespace) {
            return Err(());
        }
        let mut parts = normalized.split('@');
        let local = parts.next().ok_or(())?;
        let domain = parts.next().ok_or(())?;
        if parts.next().is_some() || local.is_empty() || domain.is_empty() {
            return Err(());
        }
        if !domain.contains('.') {
            return Err(());
        }
        let labels: Vec<&str> = domain.split('.').collect();
        if labels.iter().any(|l| l.is_empty()) {
            return Err(());
        }
        if labels.last().map(|tld| tld.len()).unwrap_or(0) < 2 {
            return Err(());
        }
        Ok(normalized)
    }

    pub fn generate_otp_code() -> String {
        let n = uuid::Uuid::new_v4().as_u128() % 1_000_000;
        format!("{n:06}")
    }

    pub fn request_code(&mut self, raw_email: &str, now_ms: u64) -> Result<String, String> {
        let copy = self.copy();
        let email = Self::validate_email(raw_email).map_err(|_| {
            let msg = copy.error_invalid_email.to_owned();
            self.error_message = Some(msg.clone());
            msg
        })?;
        let code = Self::generate_otp_code();
        self.email = email.clone();
        self.otp_digits.clear();
        self.error_message = None;
        self.step = AuthStep::VerifyCode;
        self.challenge = Some(PendingOtpChallenge {
            email,
            code: code.clone(),
            issued_at_ms: now_ms,
            expires_at_ms: now_ms.saturating_add(OTP_TTL_MS),
            resend_available_at_ms: now_ms.saturating_add(OTP_RESEND_COOLDOWN_MS),
        });
        Ok(code)
    }

    pub fn resend_code(&mut self, now_ms: u64) -> Result<String, String> {
        let copy = self.copy();
        let secs = self.resend_seconds_remaining(now_ms);
        if secs > 0 {
            let msg = copy.resend_wait_error(secs);
            self.error_message = Some(msg.clone());
            return Err(msg);
        }
        let target_email = self
            .challenge
            .as_ref()
            .map(|c| c.email.clone())
            .unwrap_or_else(|| self.email.clone());
        self.request_code(&target_email, now_ms)
    }

    /// Pushes a single ASCII digit. Returns `true` when all 6 digits are filled.
    pub fn push_otp_digit(&mut self, ch: char) -> bool {
        if !ch.is_ascii_digit() || self.otp_digits.len() >= OTP_LENGTH {
            return false;
        }
        self.otp_digits.push(ch);
        self.error_message = None;
        self.otp_digits.len() == OTP_LENGTH
    }

    pub fn pop_otp_digit(&mut self) -> bool {
        if self.otp_digits.pop().is_some() {
            self.error_message = None;
            true
        } else {
            false
        }
    }

    /// Extracts up to 6 ASCII digits from pasted text and replaces `otp_digits`.
    /// Returns `true` when all 6 digits are filled.
    pub fn paste_otp_text(&mut self, raw: &str) -> bool {
        let extracted: String = raw
            .chars()
            .filter(char::is_ascii_digit)
            .take(OTP_LENGTH)
            .collect();
        if extracted.is_empty() {
            return false;
        }
        self.otp_digits = extracted;
        self.error_message = None;
        self.otp_digits.len() == OTP_LENGTH
    }

    pub fn verify_code(&mut self, now_ms: u64) -> Result<AuthSession, String> {
        let copy = self.copy();
        let Some(challenge) = self.challenge.clone() else {
            let msg = copy.error_expired_code.to_owned();
            self.error_message = Some(msg.clone());
            return Err(msg);
        };
        if now_ms >= challenge.expires_at_ms {
            let msg = copy.error_expired_code.to_owned();
            self.error_message = Some(msg.clone());
            return Err(msg);
        }
        if self.otp_digits.len() != OTP_LENGTH || self.otp_digits != challenge.code {
            let msg = copy.error_wrong_code.to_owned();
            self.error_message = Some(msg.clone());
            return Err(msg);
        }
        let display_name = Self::derive_display_name(&challenge.email);
        let initials = Self::derive_initials(&challenge.email);
        let session = AuthSession {
            email: challenge.email,
            display_name,
            initials,
            provider: AuthProviderKind::EmailOtp,
            authenticated_at_ms: now_ms,
        };
        self.session = Some(session.clone());
        self.challenge = None;
        self.otp_digits.clear();
        self.error_message = None;
        Ok(session)
    }

    pub fn sign_in_with_google(&mut self, email_hint: Option<&str>, now_ms: u64) -> AuthSession {
        let email = email_hint
            .and_then(|e| Self::validate_email(e).ok())
            .or_else(|| {
                std::env::var("USER")
                    .ok()
                    .map(|u| format!("{u}@gmail.com"))
                    .and_then(|candidate| Self::validate_email(&candidate).ok())
            })
            .unwrap_or_else(|| "google.user@nomi.local".into());
        let display_name = Self::derive_display_name(&email);
        let initials = Self::derive_initials(&email);
        let session = AuthSession {
            email,
            display_name,
            initials,
            provider: AuthProviderKind::Google,
            authenticated_at_ms: now_ms,
        };
        self.session = Some(session.clone());
        self.challenge = None;
        self.otp_digits.clear();
        self.error_message = None;
        session
    }

    pub fn change_email(&mut self) {
        self.step = AuthStep::EmailEntry;
        self.otp_digits.clear();
        self.error_message = None;
    }

    pub fn toggle_mode(&mut self) {
        self.mode = match self.mode {
            AuthMode::Register => AuthMode::SignIn,
            AuthMode::SignIn => AuthMode::Register,
        };
        self.error_message = None;
    }

    pub fn toggle_locale(&mut self) {
        self.locale = match self.locale {
            AuthLocale::En => AuthLocale::Id,
            AuthLocale::Id => AuthLocale::En,
        };
        self.error_message = None;
    }

    pub fn sign_out(&mut self) {
        self.session = None;
        self.step = AuthStep::EmailEntry;
        self.otp_digits.clear();
        self.challenge = None;
        self.error_message = None;
        self.legal_modal = None;
    }

    pub fn resend_seconds_remaining(&self, now_ms: u64) -> u64 {
        let Some(challenge) = &self.challenge else {
            return 0;
        };
        if challenge.resend_available_at_ms > now_ms {
            (challenge.resend_available_at_ms - now_ms).div_ceil(1000)
        } else {
            0
        }
    }

    pub fn expiry_minutes_remaining(&self, now_ms: u64) -> u64 {
        let Some(challenge) = &self.challenge else {
            return 0;
        };
        (challenge.expires_at_ms.saturating_sub(now_ms) / 60_000).max(1)
    }

    pub fn derive_display_name(email: &str) -> String {
        let local = email.split('@').next().unwrap_or(email);
        let parts: Vec<String> = local
            .split(['.', '_', '-', '+'])
            .filter(|p| !p.is_empty())
            .map(|p| {
                let mut chars = p.chars();
                match chars.next() {
                    Some(first) => {
                        let mut out = first.to_uppercase().to_string();
                        out.push_str(&chars.as_str().to_lowercase());
                        out
                    }
                    None => String::new(),
                }
            })
            .collect();
        if parts.is_empty() {
            "Nomi User".into()
        } else {
            parts.join(" ")
        }
    }

    pub fn derive_initials(email_or_name: &str) -> String {
        let source = email_or_name
            .split('@')
            .next()
            .unwrap_or(email_or_name)
            .trim();
        let parts: Vec<&str> = source
            .split([' ', '.', '_', '-', '+'])
            .filter(|p| !p.is_empty())
            .collect();
        let mut chars: Vec<char> = Vec::new();
        if parts.len() >= 2 {
            for part in parts.iter().take(2) {
                if let Some(c) = part.chars().next() {
                    chars.push(c.to_ascii_uppercase());
                }
            }
        } else if let Some(first) = parts.first() {
            for c in first.chars().take(2) {
                chars.push(c.to_ascii_uppercase());
            }
        }
        if chars.is_empty() {
            "NB".into()
        } else {
            chars.into_iter().collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_validation_accepts_valid_and_rejects_malformed() {
        assert_eq!(
            AuthFlowState::validate_email("  Budi@WarungKopi.ID "),
            Ok("budi@warungkopi.id".into())
        );
        assert!(AuthFlowState::validate_email("").is_err());
        assert!(AuthFlowState::validate_email("budi").is_err());
        assert!(AuthFlowState::validate_email("budi@localhost").is_err());
        assert!(AuthFlowState::validate_email("budi@.id").is_err());
        assert!(AuthFlowState::validate_email("budi@site.a").is_err());
        assert!(AuthFlowState::validate_email("a b@site.id").is_err());
        assert!(AuthFlowState::validate_email("a@b@site.id").is_err());
    }

    #[test]
    fn request_code_sets_challenge_expiry_and_cooldown() {
        let mut state = AuthFlowState::new(None, AuthLocale::En);
        let now = 1_000_000;
        let code = state.request_code("budi@warungkopi.id", now).unwrap();

        assert_eq!(code.len(), OTP_LENGTH);
        assert!(code.chars().all(|c| c.is_ascii_digit()));
        assert_eq!(state.step, AuthStep::VerifyCode);
        assert_eq!(state.expiry_minutes_remaining(now), 15);
        assert_eq!(state.expiry_minutes_remaining(now + 1000), 14);
        assert_eq!(state.resend_seconds_remaining(now), 45);
        assert_eq!(state.resend_seconds_remaining(now + 3_000), 42);
        assert_eq!(state.resend_seconds_remaining(now + OTP_RESEND_COOLDOWN_MS), 0);

        // Resend blocked during cooldown, allowed once cooldown passes.
        assert!(state.resend_code(now + 10_000).is_err());
        let new_code = state.resend_code(now + OTP_RESEND_COOLDOWN_MS).unwrap();
        assert_eq!(new_code.len(), OTP_LENGTH);
        assert!(state.otp_digits.is_empty());
        assert!(state.error_message.is_none());
    }

    #[test]
    fn digit_push_pop_and_paste_enforce_six_digits() {
        let mut state = AuthFlowState::new(None, AuthLocale::En);
        assert!(!state.push_otp_digit('a'));
        assert!(!state.push_otp_digit('1'));
        assert!(!state.push_otp_digit('2'));
        assert!(state.pop_otp_digit());
        assert_eq!(state.otp_digits, "1");
        assert!(!state.paste_otp_text("no digits here"));
        assert_eq!(state.otp_digits, "1");
        assert!(state.paste_otp_text("Your code is 482-910 (expires soon)"));
        assert_eq!(state.otp_digits, "482910");
        assert!(!state.push_otp_digit('9'));
        assert_eq!(state.otp_digits, "482910");
    }

    #[test]
    fn verify_code_handles_wrong_expired_and_valid_codes() {
        let mut state = AuthFlowState::new(None, AuthLocale::En);
        let now = 2_000_000;
        let code = state.request_code("sari.ayu@warungkopi.id", now).unwrap();

        // Wrong code
        let wrong = if code == "000000" { "111111" } else { "000000" };
        assert!(state.paste_otp_text(wrong));
        assert!(state.verify_code(now + 1_000).is_err());
        assert!(state.error_message.is_some());
        assert!(!state.is_authenticated());

        // Expired code
        assert!(state.paste_otp_text(&code));
        assert!(state.verify_code(now + OTP_TTL_MS).is_err());
        assert!(state.error_message.is_some());

        // Valid code
        assert!(state.paste_otp_text(&code));
        let session = state.verify_code(now + 5_000).unwrap();
        assert_eq!(session.email, "sari.ayu@warungkopi.id");
        assert_eq!(session.display_name, "Sari Ayu");
        assert_eq!(session.initials, "SA");
        assert_eq!(session.provider, AuthProviderKind::EmailOtp);
        assert!(state.is_authenticated());
        assert!(state.challenge.is_none());
    }

    #[test]
    fn google_sign_in_and_sign_out_round_trip() {
        let mut state = AuthFlowState::new(None, AuthLocale::En);
        let session = state.sign_in_with_google(Some("Budi@Gmail.com"), 9_000);
        assert_eq!(session.email, "budi@gmail.com");
        assert_eq!(session.initials, "BU");
        assert_eq!(session.provider, AuthProviderKind::Google);
        assert!(state.is_authenticated());

        let json = serde_json::to_string(&session).unwrap();
        let decoded: AuthSession = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, session);

        state.sign_out();
        assert!(!state.is_authenticated());
        assert_eq!(state.step, AuthStep::EmailEntry);
        assert!(state.challenge.is_none());
        assert!(state.otp_digits.is_empty());
    }

    #[test]
    fn locale_and_mode_toggles_and_copy_helpers_work() {
        let mut state = AuthFlowState::new(None, AuthLocale::parse("en"));
        assert_eq!(state.copy().lang_toggle, "ID");
        assert_eq!(state.copy().title(state.mode), "Create your Nomi account");
        assert_eq!(
            state.copy().verify_subtitle("budi@warungkopi.id", 1),
            "We sent a 6-digit code to budi@warungkopi.id. It works for 1 minute."
        );
        assert_eq!(state.copy().resend_in(42), "Resend in 42s");

        state.toggle_mode();
        assert_eq!(state.copy().title(state.mode), "Sign in to Nomi");
        assert_eq!(state.copy().cta(state.mode), "Continue");

        state.toggle_locale();
        assert_eq!(state.locale, AuthLocale::Id);
        assert_eq!(state.locale.as_str(), "id");
        assert_eq!(state.copy().lang_toggle, "EN");
        assert_eq!(state.copy().title(state.mode), "Masuk ke Nomi");
        assert_eq!(state.copy().resend_in(42), "Kirim ulang dalam 42d");
        assert_eq!(AuthLocale::parse("id-ID"), AuthLocale::Id);
    }

    #[test]
    fn initials_derivation_handles_edge_cases() {
        assert_eq!(AuthFlowState::derive_initials("budi@warungkopi.id"), "BU");
        assert_eq!(AuthFlowState::derive_initials("budi.santoso@x.id"), "BS");
        assert_eq!(AuthFlowState::derive_initials("a@x.id"), "A");
        assert_eq!(AuthFlowState::derive_initials(""), "NB");
    }
}
