// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

/// How far a connector's process has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Phase {
    /// Nobody has wanted it yet.
    Unstarted,
    /// Started, and not yet answered `connector.hello`.
    Handshaking,
    /// Waiting for a request.
    Ready,
    /// Answering at least one.
    Busy,
    /// It ended by itself or answered `connector.hello` wrongly.
    Failed,
    /// EDM ended it.
    Stopped,
}

/// What happens to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Event {
    /// Somebody wants the connector.
    Start,
    /// It answered `connector.hello` as it should, or did not.
    HelloOk,
    /// It answered `connector.hello` wrongly, or not in time.
    HelloBad,
    /// Somebody wants to send it a request.
    Send,
    /// A request ended: answered, refused or out of time.
    Ended,
    /// Its process ended by itself.
    Exited,
    /// EDM closes, or a person switches it off.
    Stop,
}

/// What the supervisor does about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Do {
    /// Start the process and send `connector.hello`.
    SpawnAndHello,
    /// Send the request.
    SendRequest,
    /// Keep the request until there is room for it.
    Wait,
    /// Fail the request.
    Refuse,
    /// End the process.
    Kill,
    /// Nothing.
    Nothing,
}

/// One connector's process, as the supervisor counts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub struct ConnectorSession {
    /// Where it stands.
    pub phase: Phase,
    /// How many requests it is answering.
    pub inflight: u32,
    /// How many it may answer at once.
    pub max_inflight: u32,
}

impl ConnectorSession {
    /// One not started yet; it takes at least one request at a time.
    pub fn new(max_inflight: u32) -> Self {
        Self {
            phase: Phase::Unstarted,
            inflight: 0,
            max_inflight: max_inflight.max(1),
        }
    }

    /// Requests are out only while busy, and never more than allowed.
    pub fn holds(&self) -> bool {
        self.max_inflight > 0
            && self.inflight <= self.max_inflight
            && (self.inflight > 0) == (self.phase == Phase::Busy)
    }

    /// What it becomes at `event`, and what the supervisor does.
    #[cfg_attr(kani, kani::requires(self.holds()))]
    #[cfg_attr(kani, kani::ensures(|(next, act): &(ConnectorSession, Do)| next.holds()
        && next.max_inflight == self.max_inflight
        && (*act != Do::SendRequest
            || (matches!(self.phase, Phase::Ready | Phase::Busy) && next.inflight == self.inflight + 1))
        && (!matches!(self.phase, Phase::Failed | Phase::Stopped)
            || matches!(next.phase, Phase::Failed | Phase::Stopped))))]
    pub fn step(self, event: Event) -> (ConnectorSession, Do) {
        let to = |phase, inflight, act| {
            (
                ConnectorSession {
                    phase,
                    inflight,
                    ..self
                },
                act,
            )
        };
        match (self.phase, event) {
            (Phase::Failed | Phase::Stopped, Event::Start | Event::Send) => (self, Do::Refuse),
            (Phase::Failed | Phase::Stopped, _) => (self, Do::Nothing),
            (_, Event::Stop) => to(Phase::Stopped, 0, Do::Kill),
            (Phase::Unstarted, Event::Start) => to(Phase::Handshaking, 0, Do::SpawnAndHello),
            (Phase::Unstarted, Event::Send) => (self, Do::Refuse),
            (Phase::Unstarted, _) => (self, Do::Nothing),
            (_, Event::Exited) => to(Phase::Failed, 0, Do::Nothing),
            (Phase::Handshaking, Event::HelloOk) => to(Phase::Ready, 0, Do::Nothing),
            (_, Event::HelloOk | Event::HelloBad) => to(Phase::Failed, 0, Do::Kill),
            (Phase::Handshaking, Event::Send) => (self, Do::Wait),
            (Phase::Ready | Phase::Busy, Event::Send) => {
                if self.inflight < self.max_inflight {
                    to(Phase::Busy, self.inflight + 1, Do::SendRequest)
                } else {
                    (self, Do::Wait)
                }
            }
            (Phase::Busy, Event::Ended) => {
                let left = self.inflight - 1;
                to(
                    if left == 0 { Phase::Ready } else { Phase::Busy },
                    left,
                    Do::Nothing,
                )
            }
            (_, Event::Start | Event::Ended) => (self, Do::Nothing),
        }
    }
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof_for_contract(ConnectorSession::step)]
    fn verify_step() {
        let session: ConnectorSession = kani::any();
        let (next, act) = session.step(kani::any());
        kani::cover!(
            act == Do::SendRequest && next.inflight == 2,
            "a second request"
        );
        kani::cover!(
            act == Do::Wait && session.phase == Phase::Busy,
            "a full connector waits"
        );
        kani::cover!(
            session.phase == Phase::Busy && next.phase == Phase::Ready,
            "the last ends"
        );
        kani::cover!(
            next.phase == Phase::Failed && session.inflight > 0,
            "ended while busy"
        );
    }
}
