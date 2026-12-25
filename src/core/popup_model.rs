use crate::core::grouping::{ProcessCategory, ProcessGroup};

pub const MAX_ROWS: usize = 20;
pub const MAX_SUB_ROWS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterTab {
    All,
    UserApp,
    System,
}

#[derive(Debug, Clone, Default)]
pub struct PopupModel {
    pub groups: Vec<ProcessGroup>,
    pub active_tab: FilterTab,
    pub expanded_row: Option<usize>,
    pub sticky: bool,
    pub service_count: u32,
}

impl Default for FilterTab {
    fn default() -> Self {
        Self::All
    }
}

impl PopupModel {
    pub fn visible_indices(&self) -> Vec<usize> {
        self.groups
            .iter()
            .enumerate()
            .filter(|(_, g)| match self.active_tab {
                FilterTab::All => true,
                FilterTab::UserApp => g.category == ProcessCategory::UserApp,
                FilterTab::System => g.category == ProcessCategory::System,
            })
            .take(MAX_ROWS)
            .map(|(i, _)| i)
            .collect()
    }

    pub fn set_tab(&mut self, tab: FilterTab) {
        self.active_tab = tab;
        self.expanded_row = None;
    }

    pub fn update_groups(&mut self, groups: Vec<ProcessGroup>) {
        self.groups = groups;
        let vis = self.visible_indices().len();
        if let Some(exp) = self.expanded_row {
            if exp >= vis {
                self.expanded_row = None;
            }
        }
    }

    pub fn toggle_expand(&mut self, visible_row: usize) {
        let vis = self.visible_indices();
        let Some(&real_idx) = vis.get(visible_row) else {
            return;
        };
        let g = &self.groups[real_idx];
        if g.is_grouped && g.sub_procs.len() > 1 {
            if self.expanded_row == Some(visible_row) {
                self.expanded_row = None;
            } else {
                self.expanded_row = Some(visible_row);
            }
        }
    }

    pub fn aggregate_counters(&self) -> (u32, u64, u64) {
        let mut total_procs = 0u32;
        let mut user_mb = 0u64;
        let mut sys_mb = 0u64;
        for g in &self.groups {
            total_procs = total_procs.saturating_add(g.process_count);
            let mb = g.working_set_mb();
            match g.category {
                ProcessCategory::UserApp => user_mb = user_mb.saturating_add(mb),
                ProcessCategory::System => sys_mb = sys_mb.saturating_add(mb),
            }
        }
        (total_procs, user_mb, sys_mb)
    }
}
