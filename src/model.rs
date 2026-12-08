/// Map raw model identifiers to human-friendly display names.
pub fn display_name(model_id: &str) -> &str {
    // Handle both raw IDs and already-formatted names
    match model_id {
        // Raw API model IDs
        "claude-opus-4-6" => "Opus 4.6",
        "claude-sonnet-4-6" => "Sonnet 4.6",
        "claude-sonnet-4-5-20250514" => "Sonnet 4.5",
        "claude-haiku-4-5-20251001" => "Haiku 4.5",
        "claude-opus-4-20250514" => "Opus 4",
        "claude-sonnet-4-20250514" => "Sonnet 4",

        // Already formatted (from status bar)
        s if s.starts_with("Opus") => s,
        s if s.starts_with("Sonnet") => s,
        s if s.starts_with("Haiku") => s,

        // Pass through unknown
        _ => model_id,
    }
}

/// Context window size for a given model.
pub fn context_window(model_id: &str) -> u64 {
    match model_id {
        "claude-opus-4-6" | "Opus 4.6" => 1_000_000,
        _ => 200_000,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_name_maps_raw_ids_and_passes_other_names_through() {
        assert_eq!(display_name("claude-opus-4-6"), "Opus 4.6");
        assert_eq!(display_name("claude-sonnet-4-6"), "Sonnet 4.6");
        assert_eq!(display_name("claude-sonnet-4-5-20250514"), "Sonnet 4.5");
        assert_eq!(display_name("claude-haiku-4-5-20251001"), "Haiku 4.5");
        assert_eq!(display_name("claude-opus-4-20250514"), "Opus 4");
        assert_eq!(display_name("claude-sonnet-4-20250514"), "Sonnet 4");
        // Already formatted by the status bar: unchanged
        assert_eq!(display_name("Opus 4.6"), "Opus 4.6");
        assert_eq!(display_name("Haiku 9"), "Haiku 9");
        // Unknown: unchanged
        assert_eq!(display_name("gpt-5"), "gpt-5");
    }

    #[test]
    fn context_window_is_one_million_only_for_opus_4_6() {
        assert_eq!(context_window("claude-opus-4-6"), 1_000_000);
        assert_eq!(context_window("Opus 4.6"), 1_000_000);
        assert_eq!(context_window("claude-sonnet-4-6"), 200_000);
        assert_eq!(context_window("unknown"), 200_000);
    }
}
