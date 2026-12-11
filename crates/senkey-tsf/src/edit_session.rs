// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Synchronous `ITfEditSession` execution for zero-flicker UTF-16 composition updates.
//! Never injects synthetic `VK_BACK` keystrokes and never touches the clipboard.

use std::cell::RefCell;

use windows::Win32::Foundation::E_FAIL;
use windows::Win32::UI::TextServices::{
    ITfComposition, ITfCompositionSink, ITfContext, ITfContextComposition, ITfEditSession,
    ITfEditSession_Impl, ITfInsertAtSelection, INSERT_TEXT_AT_SELECTION_FLAGS, TF_AE_END,
    TF_ANCHOR_END, TF_SELECTION, TF_SELECTIONSTYLE,
};
use windows_core::{implement, Interface, Result};

use crate::session::CompositionAction;

/// Holds the active `ITfComposition` for a document context on the TSF STA thread.
pub type SharedCompositionSlot = std::rc::Rc<RefCell<Option<ITfComposition>>>;

#[implement(ITfEditSession)]
#[derive(Debug)]
pub struct SenKeyEditSession {
    context: ITfContext,
    comp_sink: ITfCompositionSink,
    active_comp: SharedCompositionSlot,
    action: CompositionAction,
}

impl SenKeyEditSession {
    pub fn new(
        context: ITfContext,
        comp_sink: ITfCompositionSink,
        active_comp: SharedCompositionSlot,
        action: CompositionAction,
    ) -> Self {
        Self {
            context,
            comp_sink,
            active_comp,
            action,
        }
    }

    fn set_caret_to_range_end(
        &self,
        ec: u32,
        range: &windows::Win32::UI::TextServices::ITfRange,
    ) -> Result<()> {
        // SAFETY: `range` is bound to `self.context` for edit cookie `ec` during `DoEditSession`.
        unsafe {
            let collapsed = range.Clone()?;
            collapsed.Collapse(ec, TF_ANCHOR_END)?;
            let sel = TF_SELECTION {
                range: core::mem::ManuallyDrop::new(Some(collapsed)),
                style: TF_SELECTIONSTYLE {
                    ase: TF_AE_END,
                    fInterimChar: false.into(),
                },
            };
            let res = self.context.SetSelection(ec, core::slice::from_ref(&sel));
            // Drop the ManuallyDrop inner Option after TSF returns.
            drop(core::mem::ManuallyDrop::into_inner(sel.range));
            res
        }
    }

    fn ensure_or_update_composition(&self, ec: u32, utf16: &[u16], end_after: bool) -> Result<()> {
        let existing = self.active_comp.borrow().clone();
        if let Some(comp) = existing {
            // SAFETY: `comp` is owned on the active TSF STA thread with valid write cookie `ec`.
            unsafe {
                let range = comp.GetRange()?;
                range.SetText(ec, 0, utf16)?;
                self.set_caret_to_range_end(ec, &range)?;
                if end_after {
                    comp.EndComposition(ec)?;
                    *self.active_comp.borrow_mut() = None;
                }
            }
            return Ok(());
        }

        if utf16.is_empty() && end_after {
            return Ok(());
        }

        // Start a brand-new TSF composition at the current selection (never fake Backspaces).
        let insert_at: ITfInsertAtSelection = self.context.cast()?;
        let ctx_comp: ITfContextComposition = self.context.cast()?;
        // SAFETY: `insert_at` and `ctx_comp` belong to `self.context`; `ec` is a read-write cookie.
        unsafe {
            let range =
                insert_at.InsertTextAtSelection(ec, INSERT_TEXT_AT_SELECTION_FLAGS(0), utf16)?;
            if end_after {
                self.set_caret_to_range_end(ec, &range)?;
            } else {
                let comp = ctx_comp.StartComposition(ec, &range, &self.comp_sink)?;
                self.set_caret_to_range_end(ec, &range)?;
                *self.active_comp.borrow_mut() = Some(comp);
            }
        }
        Ok(())
    }

    fn commit_existing_only(&self, ec: u32, text: &str) -> Result<()> {
        let existing = self.active_comp.borrow_mut().take();
        if let Some(comp) = existing {
            let utf16: Vec<u16> = text.encode_utf16().collect();
            // SAFETY: `comp` is an open composition on `self.context` and `ec` is write-locked.
            unsafe {
                let range = comp.GetRange()?;
                range.SetText(ec, 0, &utf16)?;
                self.set_caret_to_range_end(ec, &range)?;
                comp.EndComposition(ec)?;
            }
        }
        Ok(())
    }
}

impl ITfEditSession_Impl for SenKeyEditSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        match &self.action {
            CompositionAction::Update(s) => {
                let utf16: Vec<u16> = s.encode_utf16().collect();
                self.ensure_or_update_composition(ec, &utf16, false)
            }
            CompositionAction::ClearAndConsume => self.ensure_or_update_composition(ec, &[], true),
            CompositionAction::CommitAndConsume(s) => {
                let utf16: Vec<u16> = s.encode_utf16().collect();
                self.ensure_or_update_composition(ec, &utf16, true)
            }
            CompositionAction::CommitAndPassThrough(s) => self.commit_existing_only(ec, s),
        }
        .map_err(|err| {
            if err.code().is_ok() {
                windows_core::Error::from_hresult(E_FAIL)
            } else {
                err
            }
        })
    }
}
