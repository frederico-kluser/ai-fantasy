//! Raw addresses never leave this module. Each launch has one reviewed shape.
use core::arch::nvptx::{_block_dim_x, _block_idx_x, _grid_dim_x, _thread_idx_x};
use core::ptr::{read_volatile, write_volatile};
use hermeneutic_schema::batch::{DONE, FENCE, Mode};
use hermeneutic_schema::program;

/// One lane's bounded view of the row assigned by the launch geometry.
/// For cooperative rows each phase uses single writers and CTA barriers.
#[derive(Clone, Copy)]
pub(crate) struct Row {
    base: *mut u32,
    #[cfg(feature = "village")]
    prior: *const u32,
    pub mode: Mode,
    pub index: u32,
    #[cfg(any(
        feature = "village",
        feature = "budget",
        feature = "space",
        feature = "pulse",
        feature = "cast",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march",
        feature = "month",
        feature = "play"
    ))]
    pub lane: u32,
    pub width: u32,
}

impl Row {
    #[cfg(any(feature = "pulse", feature = "march"))]
    pub fn signal_page(self) -> u32 {
        self.mode.workspace() as u32 + if self.mode == Mode::Pulse { 0 } else { 32000 }
    }
    #[cfg(feature = "village")]
    pub fn resuming(self) -> bool {
        !self.prior.is_null()
    }
    #[cfg(feature = "village")]
    pub fn prior(self, i: u32) -> u32 {
        assert!(self.resuming() && i < Mode::Village.stride() as u32);
        // SAFETY: bind sets prior only for an immutable Village image in the
        // request area of an Advance allocation. No lane can write there.
        unsafe { read_volatile(self.prior.add(i as usize)) }
    }
    /// Read an initialized word, either immutable or produced before a barrier.
    #[inline(always)]
    pub fn get(self, at: u32) -> u32 {
        assert!(at < (self.mode.stride() - FENCE) as u32);
        // SAFETY: the entry creates this row only for an in-range index.
        // Each read uses an aligned word inside the complete transfer.
        unsafe { read_volatile(self.base.add(at as usize)) }
    }
    /// Write an owned word. Neither input nor guard words are writable.
    #[inline(always)]
    pub fn put(self, at: u32, value: u32) {
        assert!(at >= self.mode.header() as u32 && at < (self.mode.stride() - FENCE) as u32);
        // SAFETY: one writer per address between barriers, no host access
        // during the launch. Bounds exclude both guards and the request.
        unsafe { write_volatile(self.base.add(at as usize), value) }
    }
    #[inline(always)]
    pub fn arg(self, i: u32) -> u32 {
        assert!(i < self.mode.inputs() as u32);
        self.get(FENCE as u32 + i)
    }
    /// Used only in block-uniform control flow for cooperative entry points.
    #[inline(always)]
    #[cfg(any(
        feature = "village",
        feature = "budget",
        feature = "space",
        feature = "pulse",
        feature = "cast",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march",
        feature = "month",
        feature = "play"
    ))]
    pub fn sync(self) {
        // SAFETY: every lane in this block reaches the same barriers.
        unsafe { core::arch::nvptx::_syncthreads() }
    }
    #[cfg(any(
        feature = "budget",
        feature = "space",
        feature = "pulse",
        feature = "cast",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march",
        feature = "month",
        feature = "play"
    ))]
    pub fn team(self) -> bool {
        matches!(
            self.mode,
            Mode::Budget
                | Mode::Space
                | Mode::Pulse
                | Mode::Cast
                | Mode::Floor
                | Mode::Voice
                | Mode::Response
                | Mode::Impact
                | Mode::Chronicle
                | Mode::Interval
                | Mode::Reunion
                | Mode::Insight
                | Mode::Menu
                | Mode::Utility
                | Mode::Verdict
                | Mode::Direction
                | Mode::March
                | Mode::Play
                | Mode::Month
        )
    }
    #[cfg(any(
        feature = "budget",
        feature = "space",
        feature = "pulse",
        feature = "cast",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march",
        feature = "month",
        feature = "play"
    ))]
    pub fn clear_workspace(self) {
        self.sync();
        let mut i = self.mode.workspace() as u32 + self.lane;
        while i < (self.mode.stride() - FENCE) as u32 {
            self.put(i, 0);
            i += self.width
        }
        self.sync()
    }
    /// All accesses in an atomic frontier phase use this function.
    /// CTA barriers separate those phases from single-writer initialization.
    #[cfg(any(feature = "space", feature = "direction", feature = "march"))]
    pub fn atomic(&self, at: u32) -> &core::sync::atomic::AtomicU32 {
        assert!(at >= self.mode.workspace() as u32 && at < (self.mode.stride() - FENCE) as u32);
        // SAFETY: bind exclusively assigns this aligned CUDA allocation to
        // this block. The borrow ends before the next CTA barrier. There is
        // no simultaneous non-atomic access to an active atomic word.
        unsafe { core::sync::atomic::AtomicU32::from_ptr(self.base.add(at as usize)) }
    }
    pub(crate) fn complete(self) {
        #[cfg(any(
            feature = "budget",
            feature = "space",
            feature = "pulse",
            feature = "cast",
            feature = "floor",
            feature = "voice",
            feature = "response",
            feature = "impact",
            feature = "chronicle",
            feature = "interval",
            feature = "reunion",
            feature = "insight",
            feature = "menu",
            feature = "utility",
            feature = "verdict",
            feature = "direction",
            feature = "march",
            feature = "month",
            feature = "play"
        ))]
        if self.team() && self.lane != 0 {
            return;
        }
        let at = self.mode.header() as u32;
        self.put(at + 1, (self.index << 16) | self.width);
        self.put(at, DONE);
    }
}

/// Read the launch geometry before forming an address. Scalar helper jobs
/// use the parent block index and admit a single owning lane.
fn coordinates(count: u32, mode: Mode) -> Option<(u32, u32, u32, usize)> {
    // SAFETY: hardware registers of this one-dimensional GPU launch.
    let (group, grid, width, lane) = unsafe {
        (
            _block_idx_x(),
            _grid_dim_x(),
            _block_dim_x(),
            _thread_idx_x(),
        )
    };
    let (count, step, offset) = if count & program::INNER != 0 {
        (
            program::owner(mode, count, group, lane)?,
            Mode::Play.stride(),
            program::SLOT,
        )
    } else {
        (count, mode.stride(), 0)
    };
    if count == 0 || count > mode.limit() || !matches!(width, 64 | 128 | 256) {
        return None;
    }
    // Inner scalar jobs already filtered out nonowners. Their single writer
    // uses the parent block as its row index, like a cooperative job.
    let (index, blocks) = if mode.cooperative() || offset != 0 {
        (group, count)
    } else {
        (
            group.wrapping_mul(width).wrapping_add(lane),
            count.div_ceil(width),
        )
    };
    if grid != blocks || index >= count {
        return None;
    }
    Some((index, lane, width, index as usize * step + offset))
}

#[cfg(feature = "village")]
unsafe fn split_world(base: *mut u32, mode: Mode) -> (*mut u32, *const u32, Mode) {
    if mode == Mode::Advance {
        // SAFETY: the second half has the exact Village layout. Its guard
        // overlaps the immutable suffix of the prior, which is read-only.
        unsafe {
            (
                base.add(Mode::Village.stride()),
                base.add(FENCE).cast_const(),
                Mode::Village,
            )
        }
    } else {
        (base, core::ptr::null(), mode)
    }
}

unsafe fn bind(base: *mut u32, count: u32, mode: Mode) -> Option<Row> {
    let (index, _lane, width, word) = coordinates(count, mode)?;
    // SAFETY: the host bound count * stride to the live allocation and
    // checked alignment. An accepted row has its whole extent inside it.
    // A private launch is admitted only for an inner module at the
    // compile-time checked slot of a Play allocation of this count.
    let base = unsafe { base.add(word) };
    #[cfg(feature = "village")]
    // SAFETY: the selected row contains the full layout checked above.
    let (base, prior, mode) = unsafe { split_world(base, mode) };
    Some(Row {
        base,
        #[cfg(feature = "village")]
        prior,
        mode,
        index,
        #[cfg(any(
            feature = "village",
            feature = "budget",
            feature = "space",
            feature = "pulse",
            feature = "cast",
            feature = "floor",
            feature = "voice",
            feature = "response",
            feature = "impact",
            feature = "chronicle",
            feature = "interval",
            feature = "reunion",
            feature = "insight",
            feature = "menu",
            feature = "utility",
            feature = "verdict",
            feature = "direction",
            feature = "march",
            feature = "month",
            feature = "play"
        ))]
        lane: _lane,
        width,
    })
}

/// VIL-03. Independent villages execute concurrently, with one CTA per village.
///
/// # Safety
///
/// The allocation contains exactly `count` initialized rows of the Village
/// layout in device memory. It is aligned to four bytes and exclusively held
/// until event and stream completion. A single 1-D grid with no Y/Z aliases.
// SAFETY: one reviewed, versioned export. ABI checked by the supervisor.
#[cfg(feature = "village")]
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn hc_village_v1(base: *mut u32, count: u32) {
    // SAFETY: the loader binds this entry only to the Village layout.
    let Some(row) = (unsafe { bind(base, count, Mode::Village) }) else {
        return;
    };
    simulate(row)
}

/// Continue from a checked state and evaluate only its suffix.
///
/// # Safety
///
/// The caller supplies `count` exclusive, initialized, aligned Advance
/// records and uses one one-dimensional block per record as for Village.
// SAFETY: versioned symbol listed in the reviewed manifest.
#[cfg(feature = "village")]
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn hc_advance_v1(base: *mut u32, count: u32) {
    // SAFETY: exact dimensions are checked inside bind.
    if let Some(row) = unsafe { bind(base, count, Mode::Advance) } {
        simulate(row)
    }
}

#[cfg(feature = "village")]
#[inline(never)]
fn simulate(row: Row) {
    let accepted = crate::village::run(row);
    row.sync();
    if row.lane == 0 && accepted {
        row.complete()
    }
}

#[cfg(any(
    feature = "history",
    feature = "archive",
    feature = "settlement",
    feature = "credit",
    feature = "home",
    feature = "daily",
    feature = "vital",
    feature = "cohort",
    feature = "family",
    feature = "mind",
    feature = "disposition",
    feature = "appraisal",
    feature = "reason",
    feature = "goal",
    feature = "risk",
    feature = "moral",
    feature = "plan",
    feature = "skill",
    feature = "inventory",
    feature = "factory",
    feature = "payroll",
    feature = "market",
    feature = "finance",
    feature = "budget",
    feature = "exchange",
    feature = "relation",
    feature = "milling",
    feature = "customs",
    feature = "journey",
    feature = "entropy",
    feature = "space",
    feature = "pulse",
    feature = "cast",
    feature = "floor",
    feature = "voice",
    feature = "response",
    feature = "impact",
    feature = "chronicle",
    feature = "interval",
    feature = "reunion",
    feature = "insight",
    feature = "menu",
    feature = "utility",
    feature = "verdict",
    feature = "direction",
    feature = "march",
    feature = "month",
    feature = "play"
))]
macro_rules! independent {
    ($feature:literal,$name:ident,$mode:ident,$module:ident) => {
        #[cfg(feature=$feature)]
        /// One bounded rule call per row, with ownership fixed by Mode.
        ///
        /// # Safety
        ///
        /// The supervisor must hold a live, four-byte aligned buffer of
        /// `count` complete, initialized records of the indicated type,
        /// or a validated private mask into the same number of Play rows.
        // SAFETY: versioned, reviewed entry. Its physical geometry is checked below.
        #[unsafe(no_mangle)]
        pub unsafe extern "ptx-kernel" fn $name(base: *mut u32, count: u32) {
            // SAFETY: the loader binds the typed image and exact allocation.
            if let Some(row) = unsafe { bind(base, count, Mode::$mode) } {
                crate::rules::execute(row, crate::$module::apply);
                row.complete()
            }
        }
    };
}
#[cfg(feature = "history")]
independent!("history", hc_history_v1, History, history);
#[cfg(feature = "archive")]
independent!("archive", hc_archive_v1, Archive, archive);
#[cfg(feature = "settlement")]
independent!("settlement", hc_settlement_v1, Settlement, settlement);
#[cfg(feature = "credit")]
independent!("credit", hc_credit_v1, Credit, credit);
#[cfg(feature = "home")]
independent!("home", hc_home_v1, Home, home);
#[cfg(feature = "daily")]
independent!("daily", hc_daily_v1, Daily, daily);
#[cfg(feature = "vital")]
independent!("vital", hc_vital_v1, Vital, vital);
#[cfg(feature = "cohort")]
independent!("cohort", hc_cohort_v1, Cohort, cohort);
#[cfg(feature = "family")]
independent!("family", hc_family_v1, Family, family);
#[cfg(feature = "mind")]
independent!("mind", hc_mind_v1, Mind, mind);
#[cfg(feature = "disposition")]
independent!("disposition", hc_disposition_v1, Disposition, disposition);
#[cfg(feature = "appraisal")]
independent!("appraisal", hc_appraisal_v1, Appraisal, appraisal);
#[cfg(feature = "reason")]
independent!("reason", hc_reason_v1, Reason, reason);
#[cfg(feature = "goal")]
independent!("goal", hc_goal_v1, Goal, goal);
#[cfg(feature = "risk")]
independent!("risk", hc_risk_v1, Risk, risk);
#[cfg(feature = "moral")]
independent!("moral", hc_moral_v1, Moral, moral);
#[cfg(feature = "plan")]
independent!("plan", hc_plan_v1, Plan, plan);
#[cfg(feature = "skill")]
independent!("skill", hc_skill_v1, Skill, skill);
#[cfg(feature = "inventory")]
independent!("inventory", hc_inventory_v1, Inventory, inventory);
#[cfg(feature = "factory")]
independent!("factory", hc_factory_v1, Factory, factory);
#[cfg(feature = "payroll")]
independent!("payroll", hc_payroll_v1, Payroll, payroll);
#[cfg(feature = "market")]
independent!("market", hc_market_v1, Market, market);
#[cfg(feature = "finance")]
independent!("finance", hc_finance_v1, Finance, finance);
#[cfg(feature = "budget")]
independent!("budget", hc_budget_v1, Budget, budget);
#[cfg(feature = "exchange")]
independent!("exchange", hc_exchange_v1, Exchange, exchange);
#[cfg(feature = "relation")]
independent!("relation", hc_relation_v1, Relation, relation);
#[cfg(feature = "milling")]
independent!("milling", hc_milling_v1, Milling, milling);
#[cfg(feature = "customs")]
independent!("customs", hc_customs_v1, Customs, customs);
#[cfg(feature = "journey")]
independent!("journey", hc_journey_v1, Journey, journey);
#[cfg(feature = "entropy")]
independent!("entropy", hc_entropy_v1, Entropy, entropy);
#[cfg(feature = "space")]
independent!("space", hc_space_v1, Space, space);
#[cfg(feature = "pulse")]
independent!("pulse", hc_pulse_v1, Pulse, pulse);
#[cfg(feature = "cast")]
independent!("cast", hc_cast_v1, Cast, cast);
#[cfg(feature = "floor")]
independent!("floor", hc_floor_v1, Floor, floor);
#[cfg(feature = "voice")]
independent!("voice", hc_voice_v1, Voice, voice);
#[cfg(feature = "response")]
independent!("response", hc_response_v1, Response, response);
#[cfg(feature = "impact")]
independent!("impact", hc_impact_v1, Impact, impact);
#[cfg(feature = "chronicle")]
independent!("chronicle", hc_chronicle_v1, Chronicle, chronicle);
#[cfg(feature = "interval")]
independent!("interval", hc_interval_v1, Interval, interval);
#[cfg(feature = "reunion")]
independent!("reunion", hc_reunion_v1, Reunion, reunion);
#[cfg(feature = "insight")]
independent!("insight", hc_insight_v1, Insight, insight);
#[cfg(feature = "menu")]
independent!("menu", hc_menu_v1, Menu, menu);
#[cfg(feature = "utility")]
independent!("utility", hc_utility_v1, Utility, utility);
#[cfg(feature = "verdict")]
independent!("verdict", hc_verdict_v1, Verdict, verdict);
#[cfg(feature = "direction")]
independent!("direction", hc_direction_v1, Direction, direction);
#[cfg(feature = "march")]
independent!("march", hc_march_v1, March, march);
#[cfg(feature = "play")]
/// Service the next program request or close this block's scene.
///
/// # Safety
///
/// The driver owns `count` initialized, aligned Play rows until this
/// stream has finished. No data except the request word is read by
/// the scheduler while a scene remains open.
// SAFETY: the supervisor checks this fixed shape and pinned entry point.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn hc_play_v1(base: *mut u32, count: u32) {
    // SAFETY: the loader binds the complete outer buffer.
    if let Some(row) = unsafe { bind(base, count, Mode::Play) } {
        crate::play::process(row)
    }
}

#[cfg(feature = "month")]
/// Advance or commit the next stage of a household month.
///
/// # Safety
///
/// The driver owns `count` aligned Month records until this stream
/// completes and reads only control words during the program.
// SAFETY: exact dimensions and a closed set of reviewed modules.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn hc_month_v1(base: *mut u32, count: u32) {
    // SAFETY: the loader owns the complete allocation.
    if let Some(row) = unsafe { bind(base, count, Mode::Month) } {
        crate::month::process(row)
    }
}
