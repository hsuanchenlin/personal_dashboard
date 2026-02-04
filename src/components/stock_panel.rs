use leptos::prelude::*;

use crate::components::panel::Panel;
use crate::server_fns::stock::get_portfolio;

#[component]
pub fn StockPanel() -> impl IntoView {
    let stock_resource = Resource::new(|| (), |_| get_portfolio());

    view! {
        <Panel title="Stock Portfolio">
            <Suspense fallback=move || view! { <p class="loading">"Loading portfolio..."</p> }>
                {move || Suspend::new(async move {
                    match stock_resource.await {
                        Ok(portfolio) => {
                            let change_class = if portfolio.total_change >= 0.0 { "positive" } else { "negative" };
                            let change_sign = if portfolio.total_change >= 0.0 { "+" } else { "" };
                            view! {
                                <div class="portfolio-summary">
                                    <div class="portfolio-value">
                                        {format!("${:.2}", portfolio.total_value)}
                                    </div>
                                    <div class={format!("portfolio-change {change_class}")}>
                                        {format!("{change_sign}{:.2} ({change_sign}{:.2}%)",
                                            portfolio.total_change, portfolio.total_change_percent)}
                                    </div>
                                </div>
                                <table class="stock-table">
                                    <thead>
                                        <tr>
                                            <th>"Symbol"</th>
                                            <th>"Price"</th>
                                            <th>"Change"</th>
                                            <th>"Value"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {portfolio.holdings.into_iter().map(|holding| {
                                            let change_class = if holding.change >= 0.0 { "positive" } else { "negative" };
                                            let sign = if holding.change >= 0.0 { "+" } else { "" };
                                            let value = holding.shares * holding.price;
                                            view! {
                                                <tr>
                                                    <td class="symbol">
                                                        <div class="symbol-name">{holding.symbol.clone()}</div>
                                                        <div class="symbol-full">{holding.name}</div>
                                                    </td>
                                                    <td>{format!("${:.2}", holding.price)}</td>
                                                    <td class=change_class>
                                                        {format!("{sign}{:.2} ({sign}{:.2}%)",
                                                            holding.change, holding.change_percent)}
                                                    </td>
                                                    <td>{format!("${:.2}", value)}</td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        },
                        Err(e) => view! {
                            <p class="error">{format!("Error: {e}")}</p>
                        }.into_any(),
                    }
                })}
            </Suspense>
        </Panel>
    }
}
