use super::ContextualUserFragment;
use codex_utils_output_truncation::TruncationPolicy;
use codex_utils_output_truncation::truncate_text;

const HOOK_ADDITIONAL_CONTEXT_TRUNCATION_TOKENS: usize = 9_000;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HookAdditionalContext {
    text: String,
}

impl HookAdditionalContext {
    pub(crate) fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            text: truncate_text(
                &text,
                TruncationPolicy::Tokens(HOOK_ADDITIONAL_CONTEXT_TRUNCATION_TOKENS),
            ),
        }
    }
}

impl ContextualUserFragment for HookAdditionalContext {
    fn role(&self) -> &'static str {
        "developer"
    }

    fn markers(&self) -> (&'static str, &'static str) {
        Self::type_markers()
    }

    fn type_markers() -> (&'static str, &'static str) {
        ("", "")
    }

    fn body(&self) -> String {
        self.text.clone()
    }
}

#[cfg(test)]
#[path = "hook_additional_context_tests.rs"]
mod tests;
