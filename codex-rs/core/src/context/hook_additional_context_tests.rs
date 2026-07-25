use codex_utils_output_truncation::approx_token_count;

use super::*;

const HOOK_ADDITIONAL_CONTEXT_MAX_TOKENS: usize = 10_000;

#[test]
fn additional_context_is_bounded_for_model_history() {
    let fragment = HookAdditionalContext::new("word ".repeat(20_000));

    assert!(approx_token_count(&fragment.body()) <= HOOK_ADDITIONAL_CONTEXT_MAX_TOKENS);
}
