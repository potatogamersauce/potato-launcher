// SPDX-License-Identifier: GPL-3.0-or-later
// Written for Potato, 2027-01-01.
//! What [`super::panels_paint`] is told of the machine's sensors.

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Reading {
    /// The whole PC's processor work, in percent.
    pub(super) cpu: Option<f32>,
    /// The PC's memory: used, and all there is.
    pub(super) ram: Option<(u64, u64)>,
    pub(super) heat: Option<u32>,
    pub(super) watts: Option<f32>,
    pub(super) clock: Option<u32>,
    pub(super) hot: bool,
}
