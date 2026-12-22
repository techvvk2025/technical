//! `/import-export`: chỉ còn khung Xuất dữ liệu (đã bỏ nhập CSV, `docs/giao-dien/bao-tri.md` mục 5). Trang không có trong menu.

use leptos::prelude::*;

use crate::components::export_links::ExportPanel;
use crate::components::page::PageHeader;
use crate::state::{feature_visible, FeaturesContext};

#[component]
pub fn ImportExportPage() -> impl IntoView {
    let features = expect_context::<FeaturesContext>();

    view! {
        <PageHeader title="Xuất dữ liệu" description="Xuất dữ liệu ra CSV hoặc Excel." />
        {move || feature_visible(features, Some("maintenance.export")).then(|| view! { <ExportPanel /> })}
    }
}
