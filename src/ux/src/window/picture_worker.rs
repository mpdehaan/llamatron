// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The thread that makes the pictures of an instrument's parts, one after another, so that neither a key nor the sound
//! waits for one: of the requests for one place that it has not begun, only the newest is made.

use std::sync::mpsc::{channel, Receiver, SendError, Sender, TryRecvError};
use std::{io, thread};

use llamatron_drawing::part_picture_request::{MadePartPictures, PartPictureRequest};

/// The thread's name, as a debugger shows it.
const THREAD_NAME: &str = "llamatron pictures";

/// What the thread is told: to make some pictures, or to forget those it has not begun.
enum UiPictureOrder {
    Make(Box<PartPictureRequest>),
    Forget,
}

/// The way to the thread and back.
pub(super) struct UiPictureWorker {
    orders: Sender<UiPictureOrder>,
    made: Receiver<MadePartPictures>,
}

/// The thread has ended, as it does only where making a picture failed.
pub(super) struct UiPictureWorkerEnded;

impl From<SendError<UiPictureOrder>> for UiPictureWorkerEnded {
    fn from(_: SendError<UiPictureOrder>) -> UiPictureWorkerEnded {
        UiPictureWorkerEnded
    }
}

impl UiPictureWorker {
    /// The thread started; it ends once this is dropped.
    pub(super) fn start() -> io::Result<UiPictureWorker> {
        let (orders, arriving) = channel();
        let (sending, made) = channel();
        let thread = thread::Builder::new().name(THREAD_NAME.to_string());
        thread.spawn(move || serve(&arriving, &sending))?;
        Ok(UiPictureWorker { orders, made })
    }

    pub(super) fn ask(&self, request: PartPictureRequest) -> Result<(), UiPictureWorkerEnded> {
        Ok(self.orders.send(UiPictureOrder::Make(Box::new(request)))?)
    }

    pub(super) fn forget_requests(&self) -> Result<(), UiPictureWorkerEnded> {
        Ok(self.orders.send(UiPictureOrder::Forget)?)
    }

    /// The next pictures made, where any are ready.
    pub(super) fn next_made(&self) -> Result<Option<MadePartPictures>, UiPictureWorkerEnded> {
        match self.made.try_recv() {
            Ok(made) => Ok(Some(made)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(UiPictureWorkerEnded),
        }
    }
}

/// The thread's loop: each request made and sent back, until nothing listens.
fn serve(orders: &Receiver<UiPictureOrder>, made: &Sender<MadePartPictures>) {
    let mut wanted = Vec::new();
    while let Some(request) = next_request(orders, &mut wanted) {
        if made.send(request.make()).is_err() {
            return;
        }
    }
}

/// The request to make next, once every order that has arrived is followed; waits where there is none, and is none once
/// no more can come.
fn next_request(
    orders: &Receiver<UiPictureOrder>,
    wanted: &mut Vec<PartPictureRequest>,
) -> Option<PartPictureRequest> {
    loop {
        for order in orders.try_iter() {
            follow(order, wanted);
        }
        if !wanted.is_empty() {
            return Some(wanted.remove(0));
        }
        follow(orders.recv().ok()?, wanted);
    }
}

/// An order followed: a request in the place of an older one for the same place, or after the others.
fn follow(order: UiPictureOrder, wanted: &mut Vec<PartPictureRequest>) {
    match order {
        UiPictureOrder::Forget => wanted.clear(),
        UiPictureOrder::Make(request) => {
            match wanted.iter_mut().find(|older| older.is_for_same_place(&request)) {
                Some(older) => *older = *request,
                None => wanted.push(*request),
            }
        }
    }
}
