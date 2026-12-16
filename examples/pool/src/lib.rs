/// Whether a pool with this many active connections can accept one more.
pub fn admits(active: u32) -> bool {
    active < 8
}

#[cfg(test)]
mod tests {
    use super::admits;

    // @spec: capacity/eighth
    #[test]
    fn admits_eighth() {
        let allowed = admits(7);
        assert!(allowed);
    }

    // @spec: capacity/ninth
    #[test]
    fn refuses_ninth() {
        let allowed = admits(8);
        assert!(!allowed);
    }
}
