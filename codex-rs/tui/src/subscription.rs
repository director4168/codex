// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Subscription labels for TUI surfaces, preserving status-specific plan detail.

use codex_protocol::account::PlanType;
use codex_protocol::auth::KnownPlan;

pub(crate) enum SubscriptionDisplay {
    Status,
    Analytics,
}

impl SubscriptionDisplay {
    pub(crate) fn label(&self, plan: PlanType) -> &'static str {
        match (plan, self) {
            (PlanType::Free, _) => "Free",
            (PlanType::Go, _) => "Go",
            (PlanType::Plus, _) => "Plus",
            (PlanType::Pro, _) => "Pro 200",
            (PlanType::ProLite, _) => "Pro 100",
            (PlanType::ProMax, _) => "Pro 500",
            (PlanType::Team | PlanType::SelfServeBusinessUsageBased, _) => "Business",
            (PlanType::Business, Self::Status) => "Enterprise",
            (PlanType::SelfServeBusinessProLite, Self::Status) => "Business Premium",
            (PlanType::Business | PlanType::SelfServeBusinessProLite, Self::Analytics) => {
                "Business"
            }
            (PlanType::EnterpriseCbpAutomation, Self::Status) => "Enterprise（自动化）",
            (PlanType::EnterpriseCbpAutomation, Self::Analytics)
            | (PlanType::Enterprise | PlanType::Ent26 | PlanType::EnterpriseCbpUsageBased, _) => {
                "Enterprise"
            }
            (PlanType::Edu, Self::Status) => "Edu",
            (PlanType::EduPlus, Self::Status) => "Edu Plus",
            (PlanType::EduPro, Self::Status) => "Edu Pro",
            (PlanType::Edu | PlanType::EduPlus | PlanType::EduPro, Self::Analytics) => "Education",
            (PlanType::Sci, _) => KnownPlan::Sci.display_name(),
            (PlanType::SciPlus, _) => KnownPlan::SciPlus.display_name(),
            (PlanType::Unknown, Self::Status) => "未知",
            (PlanType::Unknown, Self::Analytics) => "账户",
        }
    }
}
