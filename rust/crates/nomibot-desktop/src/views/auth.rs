use gpui::{
    canvas, div, point, prelude::*, px, relative, rgb, rgba, AnyElement, BoxShadow, Bounds,
    ClipboardItem, Context, Div, FontWeight, Hsla, IntoElement, KeyDownEvent, MouseButton,
    PathBuilder, Pixels, Point, SharedString, Window,
};
use gpui_component::input::Input;
use gpui_component::{IconName, TitleBar};

use crate::auth::{current_time_ms, AuthStep, LegalModalKind, OTP_LENGTH};
use crate::ds::blocks::nv_mascot;
use crate::ds::primitives::{
    nv_button, nv_dialog_overlay, nv_toast, NvButtonSize, NvButtonVariant, NvToastKind,
};
use crate::ds::tokens::{CrewId, NomiTokens, R_MD, R_PILL, TEXT_META};
use crate::NomiBotApp;

impl NomiBotApp {
    pub fn submit_email_auth(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw_email = self.auth_email_input.read(cx).value().to_string();
        let now = current_time_ms();
        match self.state.auth.request_code(&raw_email, now) {
            Ok(code) => {
                self.state.last_auth_countdown_sec =
                    Some(self.state.auth.resend_seconds_remaining(now));
                self.state.toast_message = Some(self.state.auth.copy().code_sent_toast(&code));
                window.focus(&self.auth_otp_focus);
            }
            Err(_) => {
                self.state.toast_message = None;
            }
        }
        cx.notify();
    }

    pub fn resend_otp_code(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = current_time_ms();
        if let Ok(code) = self.state.auth.resend_code(now) {
            self.state.last_auth_countdown_sec =
                Some(self.state.auth.resend_seconds_remaining(now));
            self.state.toast_message = Some(self.state.auth.copy().code_sent_toast(&code));
            window.focus(&self.auth_otp_focus);
        }
        cx.notify();
    }

    pub fn verify_otp_code(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let now = current_time_ms();
        if self.state.auth.verify_code(now).is_ok() {
            self.state.last_auth_countdown_sec = None;
            self.state.persist_auth_session();
            self.state.toast_message = None;
            self.state.status_banner = None;
            self.state.refresh_all();
            self.state.refresh_permissions();
        }
        cx.notify();
    }

    pub fn on_otp_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        let key = keystroke.key.as_str();
        let mods = &keystroke.modifiers;

        if (mods.platform || mods.control) && key.eq_ignore_ascii_case("v") {
            if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                let complete = self.state.auth.paste_otp_text(&text);
                if complete {
                    self.verify_otp_code(window, cx);
                } else {
                    cx.notify();
                }
            }
            window.prevent_default();
            cx.stop_propagation();
            return;
        }

        if key == "backspace" {
            self.state.auth.pop_otp_digit();
            window.prevent_default();
            cx.stop_propagation();
            cx.notify();
            return;
        }

        if key == "enter" {
            self.verify_otp_code(window, cx);
            window.prevent_default();
            cx.stop_propagation();
            return;
        }

        if mods.platform || mods.control || mods.alt {
            return;
        }

        let maybe_digit = keystroke
            .key_char
            .as_deref()
            .and_then(|s| s.chars().next())
            .filter(|c| c.is_ascii_digit())
            .or_else(|| key.chars().next().filter(|c| key.len() == 1 && c.is_ascii_digit()));

        if let Some(ch) = maybe_digit {
            let complete = self.state.auth.push_otp_digit(ch);
            window.prevent_default();
            cx.stop_propagation();
            if complete {
                self.verify_otp_code(window, cx);
            } else {
                cx.notify();
            }
        }
    }

    pub fn submit_google_auth(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let hint = self.auth_email_input.read(cx).value().to_string();
        let hint_opt = (!hint.trim().is_empty()).then_some(hint.as_str());
        self.state
            .auth
            .sign_in_with_google(hint_opt, current_time_ms());
        self.state.last_auth_countdown_sec = None;
        self.state.persist_auth_session();
        self.state.toast_message = None;
        self.state.status_banner = None;
        self.state.refresh_all();
        self.state.refresh_permissions();
        cx.notify();
    }

    pub fn change_auth_email(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.auth.change_email();
        self.state.last_auth_countdown_sec = None;
        self.state.toast_message = None;
        let current_email = self.state.auth.email.clone();
        self.auth_email_input.update(cx, |input, cx| {
            input.set_value(current_email, window, cx);
            input.focus(window, cx);
        });
        cx.notify();
    }

    pub fn toggle_auth_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.auth.toggle_mode();
        self.auth_email_input
            .update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    pub fn toggle_auth_locale(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.auth.toggle_locale();
        self.state.persist_auth_locale();
        let placeholder = self.state.auth.copy().email_placeholder;
        self.auth_email_input.update(cx, |input, cx| {
            input.set_placeholder(placeholder, window, cx);
        });
        cx.notify();
    }

    pub fn sign_out(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_permission_guide(cx);
        self.state.permissions_reopened_from_app = false;
        self.state.agent_setup_reopened_from_app = false;
        self.state.auth.sign_out();
        self.state.last_auth_countdown_sec = None;
        self.state.persist_auth_session();
        self.state.command_palette_open = false;
        self.state.inspector_open = false;
        self.state.new_crew_dialog_open = false;
        self.state.toast_message = None;
        self.state.status_banner = None;
        let placeholder = self.state.auth.copy().email_placeholder;
        self.auth_email_input.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.set_placeholder(placeholder, window, cx);
            input.focus(window, cx);
        });
        cx.notify();
    }

    pub fn render_auth_screen(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = NomiTokens::for_mode(self.state.dark_mode);
        let copy = self.state.auth.copy();
        let now = current_time_ms();
        let is_verify = self.state.auth.step == AuthStep::VerifyCode;

        let aura_layer = render_auth_aura(&t);

        let titlebar = TitleBar::new().bg(rgba(0x00000000)).border_b_0();

        let header = div()
            .w_full()
            .px(px(28.0))
            .pt(px(12.0))
            .pb(px(8.0))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .child(nv_mascot(CrewId::Nomi, 22.0))
                    .child(
                        div()
                            .text_size(px(14.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text)
                            .child("Nomi"),
                    ),
            )
            .child(
                div()
                    .id("auth-lang-toggle")
                    .px(px(9.0))
                    .py(px(4.0))
                    .rounded(px(6.0))
                    .text_size(px(TEXT_META))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.text_2)
                    .cursor_pointer()
                    .hover(|s| s.bg(t.surface_hover).text_color(t.text))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.toggle_auth_locale(window, cx);
                    }))
                    .child(copy.lang_toggle),
            );

        let form_content = if is_verify {
            self.render_auth_verify_step(&t, copy, now, window, cx)
                .into_any_element()
        } else {
            self.render_auth_entry_step(&t, copy, cx)
                .into_any_element()
        };

        let mut footer = div()
            .w_full()
            .pb(px(28.0))
            .px(px(24.0))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(16.0));

        if !is_verify {
            let crew_showcase = [
                CrewId::Koda,
                CrewId::Dana,
                CrewId::Kala,
                CrewId::Sora,
                CrewId::Rena,
            ];
            let mut pills = div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_center()
                .gap(px(8.0));
            for crew in crew_showcase {
                pills = pills.child(
                    div()
                        .h(px(30.0))
                        .px(px(11.0))
                        .rounded(px(R_PILL))
                        .bg(t.surface)
                        .border_1()
                        .border_color(t.border)
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(nv_mascot(crew, 15.0))
                        .child(
                            div()
                                .text_size(px(TEXT_META))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_2)
                                .child(crew.display_name()),
                        ),
                );
            }
            footer = footer.child(pills);
        }

        footer = footer.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(18.0))
                .child(
                    div()
                        .id("auth-terms")
                        .cursor_pointer()
                        .text_size(px(11.5))
                        .text_color(t.text_3)
                        .hover(|s| s.text_color(t.text_2))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.auth.legal_modal = Some(LegalModalKind::Terms);
                            cx.notify();
                        }))
                        .child(copy.terms_label),
                )
                .child(
                    div()
                        .id("auth-privacy")
                        .cursor_pointer()
                        .text_size(px(11.5))
                        .text_color(t.text_3)
                        .hover(|s| s.text_color(t.text_2))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.auth.legal_modal = Some(LegalModalKind::Privacy);
                            cx.notify();
                        }))
                        .child(copy.privacy_label),
                ),
        );

        let foreground = div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .child(titlebar)
            .child(header)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .px(px(24.0))
                    .child(div().w_full().max_w(px(380.0)).child(form_content)),
            )
            .child(footer);

        let mut root = div()
            .relative()
            .size_full()
            .bg(t.bg)
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(aura_layer)
            .child(foreground);

        if let Some(msg) = self.state.toast_message.clone() {
            let pending_code = self
                .state
                .auth
                .challenge
                .as_ref()
                .map(|c| c.code.clone())
                .filter(|code| is_verify && msg.contains(code.as_str()));

            root = root.child(
                div()
                    .absolute()
                    .top(px(52.0))
                    .right(px(24.0))
                    .id("auth-toast")
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(code) = pending_code.clone() {
                            cx.write_to_clipboard(ClipboardItem::new_string(code.clone()));
                            this.state.toast_message =
                                Some(this.state.auth.copy().code_copied_toast(&code));
                        } else {
                            this.state.toast_message = None;
                        }
                        cx.notify();
                    }))
                    .child(nv_toast(msg, NvToastKind::Success, &t)),
            );
        }

        if let Some(kind) = self.state.auth.legal_modal {
            let (title, body_text) = match kind {
                LegalModalKind::Terms => (copy.terms_title, copy.terms_body),
                LegalModalKind::Privacy => (copy.privacy_title, copy.privacy_body),
            };
            let modal_body = div()
                .text_size(px(13.5))
                .line_height(relative(1.55))
                .text_color(t.text_2)
                .child(body_text)
                .into_any_element();

            let footer_btn = nv_button(
                "auth-legal-ok",
                copy.close_label,
                NvButtonVariant::Primary,
                NvButtonSize::Sm,
                None,
                None,
                &t,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.auth.legal_modal = None;
                cx.notify();
            }))
            .into_any_element();

            let close_x = nv_button(
                "auth-legal-x",
                "",
                NvButtonVariant::Ghost,
                NvButtonSize::Sm,
                Some(IconName::Close),
                None,
                &t,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.auth.legal_modal = None;
                cx.notify();
            }))
            .into_any_element();

            root = root.child(nv_dialog_overlay(
                title,
                None,
                460.0,
                modal_body,
                Some(footer_btn),
                close_x,
                &t,
            ));
        }

        root
    }

    fn render_auth_entry_step(
        &self,
        t: &NomiTokens,
        copy: crate::auth::AuthCopy,
        cx: &mut Context<Self>,
    ) -> Div {
        let mode = self.state.auth.mode;
        let has_error = self.state.auth.error_message.is_some();
        let accent_hover = Hsla {
            l: (t.accent.l + if t.dark { 0.04 } else { -0.04 }).clamp(0.0, 1.0),
            ..t.accent
        };

        div()
            .w_full()
            .flex()
            .flex_col()
            .child(div().mb(px(18.0)).child(nv_mascot(CrewId::Nomi, 38.0)))
            .child(
                div()
                    .text_size(px(24.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(t.text)
                    .child(copy.title(mode)),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .mb(px(24.0))
                    .text_size(px(13.5))
                    .line_height(relative(1.5))
                    .text_color(t.text_2)
                    .child(copy.entry_subtitle),
            )
            .child(
                div()
                    .id("auth-google-btn")
                    .w_full()
                    .h(px(44.0))
                    .rounded(px(R_MD))
                    .bg(t.surface)
                    .border_1()
                    .border_color(t.border)
                    .hover(|s| s.bg(t.surface_hover).border_color(t.border_strong))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(10.0))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.submit_google_auth(window, cx);
                    }))
                    .child(render_google_icon(16.0))
                    .child(
                        div()
                            .text_size(px(13.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text)
                            .child(copy.google_button),
                    ),
            )
            .child(
                div()
                    .my(px(18.0))
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .child(div().flex_1().h(px(1.0)).bg(t.border))
                    .child(
                        div()
                            .text_size(px(TEXT_META))
                            .text_color(t.text_3)
                            .child(copy.divider_or),
                    )
                    .child(div().flex_1().h(px(1.0)).bg(t.border)),
            )
            .child(
                div()
                    .mb(px(6.0))
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.text_2)
                    .child(copy.email_label),
            )
            .child(
                div()
                    .w_full()
                    .h(px(44.0))
                    .px(px(12.0))
                    .rounded(px(R_MD))
                    .bg(t.bg)
                    .border_1()
                    .border_color(if has_error { t.danger } else { t.border_strong })
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(&self.auth_email_input).appearance(false)),
                    ),
            )
            .when_some(self.state.auth.error_message.clone(), |d, err| {
                d.child(
                    div()
                        .mt(px(6.0))
                        .text_size(px(TEXT_META))
                        .text_color(t.danger)
                        .child(err),
                )
            })
            .child(
                div()
                    .id("auth-email-submit")
                    .mt(px(14.0))
                    .w_full()
                    .h(px(44.0))
                    .rounded(px(R_MD))
                    .bg(t.accent)
                    .hover(move |s| s.bg(accent_hover))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.submit_email_auth(window, cx);
                    }))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.accent_ink)
                            .child(copy.cta(mode)),
                    ),
            )
            .child(
                div()
                    .mt(px(18.0))
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .id("auth-switch-mode")
                            .cursor_pointer()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text_2)
                            .underline()
                            .hover(|s| s.text_color(t.text))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.toggle_auth_mode(window, cx);
                            }))
                            .child(copy.switch_mode_label(mode)),
                    ),
            )
    }

    fn render_auth_verify_step(
        &self,
        t: &NomiTokens,
        copy: crate::auth::AuthCopy,
        now_ms: u64,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let email = self
            .state
            .auth
            .challenge
            .as_ref()
            .map(|c| c.email.as_str())
            .unwrap_or(self.state.auth.email.as_str());
        let mins = self.state.auth.expiry_minutes_remaining(now_ms);
        let resend_secs = self.state.auth.resend_seconds_remaining(now_ms);
        let has_error = self.state.auth.error_message.is_some();
        let is_focused = self.auth_otp_focus.is_focused(window);
        let digits: Vec<char> = self.state.auth.otp_digits.chars().collect();
        let active_idx = digits.len().min(OTP_LENGTH - 1);

        let mut otp_row = div()
            .id("auth-otp-group")
            .track_focus(&self.auth_otp_focus)
            .on_key_down(cx.listener(Self::on_otp_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    window.focus(&this.auth_otp_focus);
                    cx.notify();
                }),
            )
            .w_full()
            .flex()
            .items_center()
            .gap(px(8.0));

        for idx in 0..OTP_LENGTH {
            let is_active = is_focused && idx == active_idx;
            let ch = digits.get(idx).copied();
            let border_color = if has_error {
                t.danger
            } else if is_active {
                t.accent
            } else {
                t.border_strong
            };

            let mut slot = div()
                .id(SharedString::from(format!("auth-otp-slot-{idx}")))
                .flex_1()
                .h(px(56.0))
                .rounded(px(R_MD))
                .bg(t.bg)
                .border_color(border_color)
                .when(is_active, |d| d.border_2())
                .when(!is_active, |d| d.border_1())
                .cursor_text()
                .flex()
                .items_center()
                .justify_center();

            slot = match ch {
                Some(digit) => slot.child(
                    div()
                        .text_size(px(20.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text)
                        .child(digit.to_string()),
                ),
                None if is_active => {
                    slot.child(div().w(px(2.0)).h(px(20.0)).rounded_full().bg(t.accent))
                }
                None => slot,
            };

            otp_row = otp_row.child(slot);
        }

        let resend_btn: AnyElement = if resend_secs > 0 {
            div()
                .id("auth-resend-btn")
                .w_full()
                .h(px(44.0))
                .rounded(px(R_MD))
                .bg(t.surface)
                .border_1()
                .border_color(t.border)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_3)
                        .child(copy.resend_in(resend_secs)),
                )
                .into_any_element()
        } else {
            div()
                .id("auth-resend-btn")
                .w_full()
                .h(px(44.0))
                .rounded(px(R_MD))
                .bg(t.surface)
                .border_1()
                .border_color(t.border_strong)
                .hover(|s| s.bg(t.surface_hover))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(|this, _, window, cx| {
                    this.resend_otp_code(window, cx);
                }))
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text)
                        .child(copy.resend_ready),
                )
                .into_any_element()
        };

        div()
            .w_full()
            .flex()
            .flex_col()
            .child(div().mb(px(18.0)).child(nv_mascot(CrewId::Nomi, 38.0)))
            .child(
                div()
                    .text_size(px(24.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(t.text)
                    .child(copy.verify_title),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .mb(px(22.0))
                    .text_size(px(13.5))
                    .line_height(relative(1.5))
                    .text_color(t.text_2)
                    .child(copy.verify_subtitle(email, mins)),
            )
            .child(otp_row)
            .when_some(self.state.auth.error_message.clone(), |d, err| {
                d.child(
                    div()
                        .mt(px(8.0))
                        .text_size(px(TEXT_META))
                        .text_color(t.danger)
                        .child(err),
                )
            })
            .child(
                div()
                    .mt(px(12.0))
                    .mb(px(14.0))
                    .text_size(px(TEXT_META))
                    .text_color(t.text_3)
                    .child(copy.spam_hint),
            )
            .child(resend_btn)
            .child(
                div()
                    .mt(px(18.0))
                    .w_full()
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .id("auth-change-email")
                            .cursor_pointer()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text_2)
                            .hover(|s| s.text_color(t.text))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.change_auth_email(window, cx);
                            }))
                            .child(copy.change_email),
                    ),
            )
    }
}

fn aura_orb(color: Hsla, diameter: f32) -> Div {
    div()
        .w(px(diameter))
        .h(px(diameter))
        .rounded_full()
        .bg(Hsla { a: 0.0, ..color })
        .shadow(vec![BoxShadow {
            color,
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(160.0),
            spread_radius: px(70.0),
        }])
}

fn render_auth_aura(t: &NomiTokens) -> Div {
    let alpha_scale = if t.dark { 0.24 } else { 0.20 };
    let tl = Hsla {
        a: alpha_scale,
        ..t.aura_1
    };
    let tr = Hsla {
        a: alpha_scale * 0.9,
        ..t.aura_2
    };
    let bl = Hsla {
        a: alpha_scale * 0.78,
        ..t.aura_3
    };
    let br = Hsla {
        a: alpha_scale * 0.92,
        ..t.aura_4
    };

    div()
        .absolute()
        .top_0()
        .right_0()
        .bottom_0()
        .left_0()
        .overflow_hidden()
        .child(div().absolute().top(px(-200.0)).left(px(-140.0)).child(aura_orb(tl, 320.0)))
        .child(div().absolute().top(px(-190.0)).right(px(-140.0)).child(aura_orb(tr, 320.0)))
        .child(div().absolute().bottom(px(-210.0)).left(px(-120.0)).child(aura_orb(bl, 340.0)))
        .child(div().absolute().bottom(px(-200.0)).right(px(-130.0)).child(aura_orb(br, 320.0)))
}

fn render_google_icon(size_px: f32) -> Div {
    div()
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .child(
            canvas(
                |_, _, _| {},
                move |bounds: Bounds<Pixels>, _, window, _| {
                    let scale = bounds.size.width / px(24.0);
                    let ox = bounds.origin.x;
                    let oy = bounds.origin.y;
                    let pt = |x: f32, y: f32| -> Point<Pixels> {
                        point(ox + px(x * scale), oy + px(y * scale))
                    };
                    // GPUI's PathBuilder::cubic_bezier_to takes (to, control_a, control_b),
                    // opposite of SVG's C(c1, c2, to) argument order.
                    let cubic = |b: &mut PathBuilder,
                                 c1x: f32,
                                 c1y: f32,
                                 c2x: f32,
                                 c2y: f32,
                                 tx: f32,
                                 ty: f32| {
                        b.cubic_bezier_to(pt(tx, ty), pt(c1x, c1y), pt(c2x, c2y));
                    };

                    // Blue (#4285F4)
                    let mut blue = PathBuilder::fill();
                    blue.move_to(pt(22.56, 12.25));
                    cubic(&mut blue, 22.56, 11.47, 22.49, 10.72, 22.36, 10.0);
                    blue.line_to(pt(12.0, 10.0));
                    blue.line_to(pt(12.0, 14.26));
                    blue.line_to(pt(17.92, 14.26));
                    cubic(&mut blue, 17.66, 15.63, 16.88, 16.79, 15.71, 17.57);
                    blue.line_to(pt(15.71, 20.34));
                    blue.line_to(pt(19.28, 20.34));
                    cubic(&mut blue, 21.36, 18.42, 22.56, 15.60, 22.56, 12.25);
                    blue.close();
                    if let Ok(path) = blue.build() {
                        window.paint_path(path, rgb(0x4285F4));
                    }

                    // Green (#34A853)
                    let mut green = PathBuilder::fill();
                    green.move_to(pt(12.0, 23.0));
                    cubic(&mut green, 14.97, 23.0, 17.46, 22.02, 19.28, 20.34);
                    green.line_to(pt(15.71, 17.57));
                    cubic(&mut green, 14.73, 18.23, 13.48, 18.63, 12.0, 18.63);
                    cubic(&mut green, 9.14, 18.63, 6.71, 16.70, 5.84, 14.10);
                    green.line_to(pt(2.18, 14.10));
                    green.line_to(pt(2.18, 16.94));
                    cubic(&mut green, 3.99, 20.53, 7.70, 23.0, 12.0, 23.0);
                    green.close();
                    if let Ok(path) = green.build() {
                        window.paint_path(path, rgb(0x34A853));
                    }

                    // Yellow (#FBBC05)
                    let mut yellow = PathBuilder::fill();
                    yellow.move_to(pt(5.84, 14.09));
                    cubic(&mut yellow, 5.62, 13.43, 5.49, 12.73, 5.49, 12.0);
                    cubic(&mut yellow, 5.49, 11.27, 5.62, 10.57, 5.84, 9.91);
                    yellow.line_to(pt(5.84, 7.07));
                    yellow.line_to(pt(2.18, 7.07));
                    cubic(&mut yellow, 1.43, 8.55, 1.0, 10.22, 1.0, 12.0);
                    cubic(&mut yellow, 1.0, 13.78, 1.43, 15.45, 2.18, 16.93);
                    yellow.line_to(pt(5.03, 14.71));
                    yellow.line_to(pt(5.84, 14.09));
                    yellow.close();
                    if let Ok(path) = yellow.build() {
                        window.paint_path(path, rgb(0xFBBC05));
                    }

                    // Red (#EA4335)
                    let mut red = PathBuilder::fill();
                    red.move_to(pt(12.0, 5.38));
                    cubic(&mut red, 13.62, 5.38, 15.06, 5.94, 16.21, 7.02);
                    red.line_to(pt(19.36, 3.87));
                    cubic(&mut red, 17.45, 2.09, 14.97, 1.0, 12.0, 1.0);
                    cubic(&mut red, 7.70, 1.0, 3.99, 3.47, 2.18, 7.07);
                    red.line_to(pt(5.84, 9.91));
                    cubic(&mut red, 6.71, 7.31, 9.14, 5.38, 12.0, 5.38);
                    red.close();
                    if let Ok(path) = red.build() {
                        window.paint_path(path, rgb(0xEA4335));
                    }
                },
            )
            .w(px(size_px))
            .h(px(size_px)),
        )
}
