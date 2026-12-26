"""Pinned opt-in probe inputs; these do not grant production admission."""

MODEL = "models/qwen3-4b-instruct/Qwen3-4B-Q4_K_M.gguf"
MODELS = {
    "qwen3-4b": (
        MODEL,
        "7485fe6f11af29433bc51cab58009521f205840f5b4ae3a32fa7f92e8534fdf5",
    ),
    "qwen3-8b": (
        "models/qwen3-8b/Qwen3-8B-Q4_K_M.gguf",
        "d98cdcbd03e17ce47681435b5150e34c1417f50b5c0019dd560e4882c5745785",
    ),
}
