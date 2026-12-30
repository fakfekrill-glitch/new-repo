use crate::i18n::{copy, format_error_summary};
use crate::models::{is_valid_email, safe_http_url, sanitize_single_line, Lang, Profile};
use crate::state::{copy_text_to_clipboard, encode_uri_component};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

const MAX_NAME_CHARS: usize = 100;
const MAX_EMAIL_CHARS: usize = 254;
const MAX_SUBJECT_CHARS: usize = 150;
const MAX_MESSAGE_CHARS: usize = 2000;
const MAX_MAILTO_URI_LEN: usize = 1900;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct FormErrors {
    name: bool,
    email: bool,
    subject: bool,
    message: bool,
}

impl FormErrors {
    fn count(&self) -> usize {
        [self.name, self.email, self.subject, self.message]
            .into_iter()
            .filter(|flag| *flag)
            .count()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SubmittedDraft {
    name: String,
    email: String,
    subject: String,
    message: String,
    formatted: String,
}

#[component]
pub fn ContactSection(
    profile: Signal<Option<Profile>>,
    has_notes: Signal<bool>,
    lang: ReadSignal<Lang>,
) -> impl IntoView {
    let (sender_name, set_sender_name) = signal(String::new());
    let (sender_email, set_sender_email) = signal(String::new());
    let (subject, set_subject) = signal(String::new());
    let (message, set_message) = signal(String::new());
    let (errors, set_errors) = signal(FormErrors::default());
    let (submitted_draft, set_submitted_draft) = signal::<Option<SubmittedDraft>>(None);
    let (copy_feedback, set_copy_feedback) = signal::<Option<(bool, String)>>(None);
    let (email_copy_feedback, set_email_copy_feedback) = signal::<Option<(bool, String)>>(None);

    let name_ref = NodeRef::<html::Input>::new();
    let email_ref = NodeRef::<html::Input>::new();
    let subject_ref = NodeRef::<html::Input>::new();
    let message_ref = NodeRef::<html::Textarea>::new();

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        set_copy_feedback.set(None);

        let name_val = sender_name.get().trim().to_string();
        let email_val = sender_email.get().trim().to_string();
        let subject_val = sanitize_single_line(&subject.get(), MAX_SUBJECT_CHARS);
        let message_val = message.get().trim().to_string();

        let next_errors = FormErrors {
            name: name_val.chars().count() < 2 || name_val.chars().count() > MAX_NAME_CHARS,
            email: !is_valid_email(&email_val) || email_val.chars().count() > MAX_EMAIL_CHARS,
            subject: subject_val.chars().count() < 3
                || subject_val.chars().count() > MAX_SUBJECT_CHARS,
            message: message_val.chars().count() < 10
                || message_val.chars().count() > MAX_MESSAGE_CHARS,
        };

        if next_errors.count() > 0 {
            set_submitted_draft.set(None);
            set_errors.set(next_errors);

            if next_errors.name {
                if let Some(el) = name_ref.get() {
                    let _ = el.focus();
                }
            } else if next_errors.email {
                if let Some(el) = email_ref.get() {
                    let _ = el.focus();
                }
            } else if next_errors.subject {
                if let Some(el) = subject_ref.get() {
                    let _ = el.focus();
                }
            } else if let Some(el) = message_ref.get() {
                let _ = el.focus();
            }
            return;
        }

        set_errors.set(FormErrors::default());
        let c = copy(lang.get_untracked());
        let formatted = format!(
            "{}: {}\n{}: {} <{}>\n\n{}",
            c.draft_subj_label, subject_val, c.draft_from_label, name_val, email_val, message_val
        );
        set_submitted_draft.set(Some(SubmittedDraft {
            name: name_val,
            email: email_val,
            subject: subject_val,
            message: message_val,
            formatted,
        }));
    };

    let on_copy_draft = move |_| {
        let Some(content) = submitted_draft.get().map(|d| d.formatted) else {
            return;
        };
        let copied_msg = copy(lang.get_untracked()).draft_copied;
        spawn_local(async move {
            match copy_text_to_clipboard(&content).await {
                Ok(()) => set_copy_feedback.set(Some((true, copied_msg.to_string()))),
                Err(err) => set_copy_feedback.set(Some((false, err))),
            }
        });
    };

    let on_reset_form = move |_| {
        set_sender_name.set(String::new());
        set_sender_email.set(String::new());
        set_subject.set(String::new());
        set_message.set(String::new());
        set_errors.set(FormErrors::default());
        set_submitted_draft.set(None);
        set_copy_feedback.set(None);
    };

    let build_mailto_href = move |draft: &SubmittedDraft| -> Option<String> {
        let p = profile.get()?;
        if !p.email_is_configured || !is_valid_email(&p.email_placeholder) {
            return None;
        }
        let c = copy(lang.get_untracked());
        let safe_subject = sanitize_single_line(&draft.subject, MAX_SUBJECT_CHARS);
        let subj = encode_uri_component(&safe_subject);
        let body = encode_uri_component(&format!(
            "{}: {}\nEmail: {}\n\n{}",
            c.label_name,
            sanitize_single_line(&draft.name, MAX_NAME_CHARS),
            sanitize_single_line(&draft.email, MAX_EMAIL_CHARS),
            draft.message
        ));
        let uri = format!(
            "mailto:{}?subject={}&body={}",
            p.email_placeholder.trim(),
            subj,
            body
        );
        (uri.len() <= MAX_MAILTO_URI_LEN).then_some(uri)
    };

    view! {
        <section id="kontak" class="section" data-reveal="">
            <div class="container contact-layout">
                <div class="contact-info">
                    <span class="section-index">
                        {move || if has_notes.get() { "05" } else { "04" }}
                    </span>
                    <h2 class="section-title">
                        {move || copy(lang.get()).contact_title}
                    </h2>
                    <p class="section-lead">
                        {move || copy(lang.get()).contact_lead}
                    </p>

                    <dl class="contact-channels">
                        <div class="contact-channel-item">
                            <dt>"Email"</dt>
                            <dd>
                                {move || match profile.get() {
                                    Some(p) if p.email_is_configured && is_valid_email(&p.email_placeholder) => {
                                        let email_str = p.email_placeholder.trim().to_string();
                                        let href = format!("mailto:{}", email_str);
                                        let email_for_copy = email_str.clone();
                                        view! {
                                            <div class="email-channel-stack">
                                                <div class="email-channel-row">
                                                    <a class="text-link" href=href>{email_str}</a>
                                                    <button
                                                        type="button"
                                                        class="inline-action-btn"
                                                        on:click=move |_| {
                                                            let target = email_for_copy.clone();
                                                            let copied_msg = copy(lang.get_untracked()).email_copied;
                                                            spawn_local(async move {
                                                                match copy_text_to_clipboard(&target).await {
                                                                    Ok(()) => set_email_copy_feedback.set(Some((true, copied_msg.to_string()))),
                                                                    Err(err) => set_email_copy_feedback.set(Some((false, err))),
                                                                }
                                                            });
                                                        }
                                                    >
                                                        {move || copy(lang.get()).copy_email}
                                                    </button>
                                                </div>
                                                {move || email_copy_feedback.get().map(|(ok, text)| {
                                                    if ok {
                                                        view! { <p class="copy-status" role="status">{text}</p> }.into_any()
                                                    } else {
                                                        view! { <p class="field-error" role="alert">{text}</p> }.into_any()
                                                    }
                                                })}
                                            </div>
                                        }.into_any()
                                    }
                                    Some(p) => view! {
                                        <span>
                                            {p.email_placeholder}
                                            " "
                                            <span class="placeholder-note">
                                                {move || copy(lang.get()).email_not_active}
                                            </span>
                                        </span>
                                    }.into_any(),
                                    None => view! { <span>"daluraziq2@gmail.com"</span> }.into_any(),
                                }}
                            </dd>
                        </div>

                        <div class="contact-channel-item">
                            <dt>"GitHub"</dt>
                            <dd>
                                {move || match profile.get().and_then(|p| safe_http_url(&p.github_url)) {
                                    Some(url) => {
                                        let href = url.clone();
                                        view! {
                                            <a
                                                class="text-link"
                                                href=href
                                                target="_blank"
                                                rel="noopener noreferrer"
                                                referrerpolicy="no-referrer"
                                            >
                                                {url}
                                            </a>
                                        }.into_any()
                                    }
                                    None => view! {
                                        <span class="inline-note">
                                            {move || copy(lang.get()).not_set}
                                        </span>
                                    }.into_any(),
                                }}
                            </dd>
                        </div>

                        {move || {
                            profile
                                .get()
                                .map(|p| p.website_label.trim().to_string())
                                .filter(|label| !label.is_empty() && !label.starts_with('['))
                                .map(|label| {
                                    view! {
                                        <div class="contact-channel-item">
                                            <dt>"Domain"</dt>
                                            <dd>{label}</dd>
                                        </div>
                                    }
                                })
                        }}
                    </dl>
                </div>

                <form class="contact-form" novalidate=true on:submit=on_submit>
                    {move || {
                        let count = errors.get().count();
                        (count > 0).then(|| {
                            view! {
                                <div class="form-feedback form-feedback-error" role="alert">
                                    <p>{move || format_error_summary(lang.get(), count)}</p>
                                </div>
                            }
                        })
                    }}

                    <div class="form-field">
                        <label for="contact-name" class="field-label">
                            {move || copy(lang.get()).label_name}
                        </label>
                        <input
                            id="contact-name"
                            node_ref=name_ref
                            type="text"
                            class="text-input"
                            autocomplete="name"
                            maxlength="100"
                            placeholder=move || copy(lang.get()).placeholder_name
                            prop:value=move || sender_name.get()
                            aria-invalid=move || if errors.get().name { "true" } else { "false" }
                            aria-describedby=move || errors.get().name.then_some("contact-name-error")
                            on:input=move |ev| {
                                set_sender_name.set(event_target_value(&ev));
                                set_errors.update(|e| e.name = false);
                            }
                        />
                        {move || errors.get().name.then(|| view! {
                            <p id="contact-name-error" class="field-error" role="alert">
                                {move || copy(lang.get()).err_name}
                            </p>
                        })}
                    </div>

                    <div class="form-field">
                        <label for="contact-email" class="field-label">"Email"</label>
                        <input
                            id="contact-email"
                            node_ref=email_ref
                            type="email"
                            class="text-input"
                            autocomplete="email"
                            maxlength="254"
                            placeholder=move || copy(lang.get()).placeholder_email
                            prop:value=move || sender_email.get()
                            aria-invalid=move || if errors.get().email { "true" } else { "false" }
                            aria-describedby=move || errors.get().email.then_some("contact-email-error")
                            on:input=move |ev| {
                                set_sender_email.set(event_target_value(&ev));
                                set_errors.update(|e| e.email = false);
                            }
                        />
                        {move || errors.get().email.then(|| view! {
                            <p id="contact-email-error" class="field-error" role="alert">
                                {move || copy(lang.get()).err_email}
                            </p>
                        })}
                    </div>

                    <div class="form-field">
                        <label for="contact-subject" class="field-label">
                            {move || copy(lang.get()).label_subject}
                        </label>
                        <input
                            id="contact-subject"
                            node_ref=subject_ref
                            type="text"
                            class="text-input"
                            maxlength="150"
                            placeholder=move || copy(lang.get()).placeholder_subject
                            prop:value=move || subject.get()
                            aria-invalid=move || if errors.get().subject { "true" } else { "false" }
                            aria-describedby=move || errors.get().subject.then_some("contact-subject-error")
                            on:input=move |ev| {
                                set_subject.set(event_target_value(&ev));
                                set_errors.update(|e| e.subject = false);
                            }
                        />
                        {move || errors.get().subject.then(|| view! {
                            <p id="contact-subject-error" class="field-error" role="alert">
                                {move || copy(lang.get()).err_subject}
                            </p>
                        })}
                    </div>

                    <div class="form-field">
                        <div class="field-label-row">
                            <label for="contact-message" class="field-label">
                                {move || copy(lang.get()).label_message}
                            </label>
                            <span
                                class=move || {
                                    if message.get().chars().count() >= 1900 {
                                        "char-counter is-near-limit"
                                    } else {
                                        "char-counter"
                                    }
                                }
                                aria-live="polite"
                            >
                                {move || format!("{} / {}", message.get().chars().count(), MAX_MESSAGE_CHARS)}
                            </span>
                        </div>
                        <textarea
                            id="contact-message"
                            node_ref=message_ref
                            class="text-area"
                            maxlength="2000"
                            placeholder=move || copy(lang.get()).placeholder_message
                            prop:value=move || message.get()
                            aria-invalid=move || if errors.get().message { "true" } else { "false" }
                            aria-describedby=move || errors.get().message.then_some("contact-message-error")
                            on:input=move |ev| {
                                set_message.set(event_target_value(&ev));
                                set_errors.update(|e| e.message = false);
                            }
                        ></textarea>
                        {move || errors.get().message.then(|| view! {
                            <p id="contact-message-error" class="field-error" role="alert">
                                {move || copy(lang.get()).err_message}
                            </p>
                        })}
                    </div>

                    <div class="feedback-actions">
                        <button type="submit" class="btn btn-primary">
                            {move || copy(lang.get()).submit_draft}
                        </button>
                        <button type="button" class="btn btn-ghost" on:click=on_reset_form>
                            {move || copy(lang.get()).clear_form}
                        </button>
                    </div>

                    {move || submitted_draft.get().map(|draft| {
                        let mailto = build_mailto_href(&draft);
                        view! {
                            <div class="form-feedback form-feedback-success" aria-live="polite">
                                <p class="feedback-heading">
                                    {move || copy(lang.get()).draft_heading}
                                </p>
                                <p class="inline-note">
                                    {move || copy(lang.get()).draft_note}
                                </p>
                                <pre class="draft-preview">{draft.formatted}</pre>
                                <div class="feedback-actions">
                                    <button
                                        type="button"
                                        class="btn btn-secondary"
                                        on:click=on_copy_draft
                                    >
                                        {move || copy(lang.get()).copy_draft}
                                    </button>
                                    {mailto.map(|href| {
                                        view! {
                                            <a href=href class="btn btn-primary">
                                                {move || copy(lang.get()).open_mail_app}
                                            </a>
                                        }
                                    })}
                                </div>
                                {move || copy_feedback.get().map(|(ok, text)| {
                                    if ok {
                                        view! { <p class="copy-status" role="status">{text}</p> }.into_any()
                                    } else {
                                        view! { <p class="field-error" role="alert">{text}</p> }.into_any()
                                    }
                                })}
                            </div>
                        }
                    })}
                </form>
            </div>
        </section>
    }
}
