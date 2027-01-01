// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a component stands for where no curve could show its settings, such as the robot that speaks.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Portrait {
    /// A computer whose screen is a face.
    TalkingComputer,
    /// A robot whose antenna gives off rings.
    RobotWithAntenna,
    /// A tin robot wound by a key.
    WindUpRobot,
}
