use super::Shell;
/// A solid body composed of shells.
#[derive(Debug, Clone)]
pub struct Solid {
    id: u64,
    outer_shell: Shell,
    inner_shells: Vec<Shell>,
}
impl Solid {
    /// Create a solid from an id and an outer shell.
    pub fn new(id: u64, outer_shell: Shell) -> Self {
        Self { id, outer_shell, inner_shells: Vec::new() }
    }
    /// The solid id.
    pub fn id(&self) -> u64 {
        self.id
    }
    /// The outer shell.
    pub fn outer_shell(&self) -> &Shell {
        &self.outer_shell
    }
    /// Add an inner (void) shell.
    pub fn add_inner_shell(&mut self, shell: Shell) {
        self.inner_shells.push(shell);
    }
    /// All inner shells.
    pub fn inner_shells(&self) -> &[Shell] {
        &self.inner_shells
    }
}
