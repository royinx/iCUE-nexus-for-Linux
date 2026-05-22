// src/modes/mod.rs
pub mod clock;
pub mod shortcut;
pub mod todo;

// 重新導出方便外面的 main.rs 直接呼叫
pub use clock::ClockMode;
pub use shortcut::ShortcutMode;
pub use todo::TodoListMode;