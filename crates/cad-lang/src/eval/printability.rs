//! `printability(part, nozzle=0.4, max_overhang=45, bed=[x, y, z], up=[0, 0, 1])`: the
//! 3D-print check of a part, and `expect(report, support_area=...)` on it.

use cad_kernel::Kernel;

use super::{Args, Ev, Value};
use crate::{LangError, Pos};

impl<K: Kernel> Ev<'_, K> {
    /// `printability(...)`: measures the part and records the report for the observation.
    pub(super) fn printability(&self, _a: &Args<K::Shape>) -> Result<Value<K::Shape>, LangError> {
        let _report = Value::<K::Shape>::Printability;
        todo!("T162: printability")
    }
}

/// `expect(report, support_area=..., ...)` on a printability report.
pub(super) fn expect_printability<S>(
    _at: Pos,
    _report: &crate::Printability,
    _rest: Vec<(Value<S>, Pos)>,
    _keywords: &[(&str, Value<S>, Pos)],
) -> Result<super::checks::Bare, LangError> {
    todo!("T162: expect on printability")
}
