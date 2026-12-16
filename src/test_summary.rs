//! Interpret the final libtest summaries, including workspaces with empty targets.
//! The "running N tests" banner includes ignored cases and is never proof of a pass.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Summary {
    pub passed: usize,
    pub failed: usize,
    pub ignored: usize,
}

impl Summary {
    pub fn parse(stdout: &str) -> Option<Self> {
        let mut total = Self::default();
        let mut found = false;
        let mut pending = None;
        for line in stdout.lines().map(str::trim) {
            if let Some(count) = line
                .strip_prefix("running ")
                .and_then(|s| s.strip_suffix(" tests").or_else(|| s.strip_suffix(" test")))
                && pending.replace(count.parse::<usize>().ok()?).is_some()
            {
                return None;
            }
            let Some(result) = line.strip_prefix("test result: ") else {
                continue;
            };
            let (status, counts) = result.split_once(". ")?;
            let mut fields = counts.split(';').map(str::trim);
            let passed = fields
                .next()?
                .strip_suffix(" passed")?
                .parse::<usize>()
                .ok()?;
            let failed = fields
                .next()?
                .strip_suffix(" failed")?
                .parse::<usize>()
                .ok()?;
            let ignored = fields
                .next()?
                .strip_suffix(" ignored")?
                .parse::<usize>()
                .ok()?;
            if !matches!((status, failed), ("ok", 0) | ("FAILED", 1..))
                || pending.take()? != passed.checked_add(failed)?.checked_add(ignored)?
            {
                return None;
            }
            total.passed = total.passed.checked_add(passed)?;
            total.failed = total.failed.checked_add(failed)?;
            total.ignored = total.ignored.checked_add(ignored)?;
            found = true;
        }
        (found && pending.is_none()).then_some(total)
    }
}

#[cfg(test)]
mod tests {
    use super::Summary;

    #[test]
    fn incomplete_or_inconsistent_output_has_no_verdict() {
        for output in [
            "",
            "running 1 test",
            "running 1 test\ntest result: ok",
            "test result: ok. 1 passed; 0 failed; 0 ignored",
            "running 1 test\ntest result: ok. 0 passed; 0 failed; 0 ignored",
            "running 1 test\ntest result: ok. 0 passed; 1 failed; 0 ignored",
            "running 1 test\ntest result: ok. 1 passed; 0 failed; 0 ignored\nrunning 1 test",
        ] {
            assert_eq!(Summary::parse(output), None, "{output}");
        }
    }
}
