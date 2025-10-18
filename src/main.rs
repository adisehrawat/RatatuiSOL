use color_eyre::owo_colors::OwoColorize;
use ratatui::{
    crossterm::event::{ self, Event, KeyCode, KeyEventKind },
    layout::{ self, Alignment, Constraint, Direction, Layout, Margin, Rect },
    style::{ Color, Style, Stylize },
    text::{ Line, Span, Text },
    widgets::{ Block, BorderType, Borders, Padding, Paragraph, Wrap },
    DefaultTerminal,
    Frame,
};
use anyhow::Result;
use solana_client::{ nonblocking::rpc_client::RpcClient, rpc_config::RpcTransactionConfig };
use solana_sdk::{
    commitment_config::CommitmentConfig,
    native_token::LAMPORTS_PER_SOL,
    signature::Signature,
    transaction::{ Transaction, TransactionVersion },
};
use solana_transaction_status_client_types::{
    option_serializer::OptionSerializer,
    EncodedConfirmedTransactionWithStatusMeta,
    EncodedTransaction,
    UiInstruction,
    UiMessage,
    UiParsedInstruction,
    UiPartiallyDecodedInstruction,
    UiTransaction,
    UiTransactionEncoding,
    UiTransactionStatusMeta,
    UiTransactionTokenBalance,
};
use chrono::{ NaiveDateTime, Utc, TimeZone };
use std::str::FromStr;
use serde_json::Value;
use serde::Serialize;

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install().map_err(|e| anyhow::anyhow!(e))?;
    let mut terminal = ratatui::init();

    let tx_sig = Signature::from_str(
        "4cPBoo44asjoMXncZZBg19CvkAzvSjCXLzsLGGR25S1nv2EHFeTDtTS5sFHxwQFTa1THhbRnsRixqBV24VDBf59X"
    )?;

    let mut transaction = parse_transaction(tx_sig).await?;

    // let transaction_display = to_display(&transaction);

    let result = run(&mut terminal, &mut transaction).await;

    ratatui::restore();
    result
}

async fn run(
    terminal: &mut DefaultTerminal,
    transaction: &mut EncodedConfirmedTransactionWithStatusMeta
) -> Result<()> {
    let mut scroll: u16 = 0;
    loop {
        terminal.draw(|f: &mut Frame<'_>| draw(f, transaction, scroll))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') => {
                        break Ok(());
                    }
                    KeyCode::Down => {
                        scroll = scroll.saturating_add(1);
                    }
                    KeyCode::Up => {
                        scroll = scroll.saturating_sub(1);
                    }
                    KeyCode::PageDown => {
                        scroll = scroll.saturating_add(10);
                    }
                    KeyCode::PageUp => {
                        scroll = scroll.saturating_sub(10);
                    }
                    _ => {}
                }
            }
        }
    }
}

fn draw(
    frame: &mut Frame,
    transaction_display: &mut EncodedConfirmedTransactionWithStatusMeta,
    scroll: u16
) {

    let block = Block::new()
        .border_type(BorderType::Rounded)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White))
        .style(Style::default())
        .padding(Padding::top(2))
        .title("Transaction Viewer");

    let area = frame.area();

    frame.render_widget(block.clone(), area);

    let mut lines: Vec<Line> = Vec::new();

    overview_tab(&mut lines, &transaction_display);

    // for tx in &transaction_displays {
    //     lines.push(
    //         Line::from(
    //             vec![
    //                 Span::styled(
    //                     "═══════════════════════════════════════════════════════════",
    //                     Style::default().fg(Color::DarkGray)
    //                 )
    //             ]
    //         )
    //     );

    //     lines.push(
    //         Line::from(
    //             vec![
    //                 Span::styled("Slot: ", Style::default().fg(Color::Yellow)),
    //                 Span::raw(tx.slot.to_string())
    //             ]
    //         )
    //     );

    //     if let Some(bt) = tx.block_time {
    //         if let Some(dt) = NaiveDateTime::from_timestamp_opt(bt, 0) {
    //             lines.push(
    //                 Line::from(
    //                     vec![
    //                         Span::styled("Block Time: ", Style::default().fg(Color::Cyan)),
    //                         Span::raw(Utc.from_utc_datetime(&dt).to_string())
    //                     ]
    //                 )
    //             );
    //         }
    //     } else {
    //         lines.push(Line::from("Block Time: N/A"));
    //     }

    //     if let EncodedTransaction::Json(ui_tx) = &tx.transaction.transaction {
    //         if let Some(sig) = ui_tx.signatures.first() {
    //             lines.push(
    //                 Line::from(
    //                     vec![
    //                         Span::styled("Signature: ", Style::default().fg(Color::Green)),
    //                         Span::raw(sig.clone())
    //                     ]
    //                 )
    //             );
    //         }
    //     }

    //     lines.push(
    //         Line::from(
    //             vec![Span::styled("Instructions:", Style::default().fg(Color::White).bold())]
    //         )
    //     );

    //     if let EncodedTransaction::Json(ui_tx) = &tx.transaction.transaction {
    //         match &ui_tx.message {
    //             UiMessage::Parsed(parsed_msg) => {
    //                 // Loop over parsed instructions
    //                 for (i, inst) in parsed_msg.instructions.iter().enumerate() {
    //                     push_instruction_lines(&mut lines, inst, i);
    //                 }
    //             }
    //             UiMessage::Raw(raw_msg) => {
    //                 // Loop over raw instructions
    //                 for (i, inst) in raw_msg.instructions.iter().enumerate() {
    //                     lines.push(
    //                         Line::from(
    //                             vec![
    //                                 Span::styled(
    //                                     format!("  ─ Raw Instruction [{}]", i + 1),
    //                                     Style::default().fg(Color::Gray)
    //                                 )
    //                             ]
    //                         )
    //                     );
    //                     lines.push(Line::from(format!("    {:?}", inst)));
    //                 }
    //             }
    //         }
    //     }

    //     if let Some(meta) = &tx.transaction.meta {
    //         lines.push(
    //             Line::from(
    //                 vec![
    //                     Span::styled("Meta Information", Style::default().fg(Color::Magenta).bold())
    //                 ]
    //             )
    //         );
    //         lines.push(Line::from(format!("   Fee: {}", meta.fee)));

    //         if let OptionSerializer::Some(pre) = &meta.pre_token_balances {
    //             lines.push(
    //                 Line::from(
    //                     Span::styled("Pre Token Balances:", Style::default().fg(Color::Cyan).bold())
    //                 )
    //             );
    //             for b in pre {
    //                 lines.push(
    //                     Line::from(
    //                         vec![
    //                             Span::styled("   Account: ", Style::default().fg(Color::Yellow)),
    //                             Span::raw(
    //                                 (
    //                                     match &b.owner {
    //                                         OptionSerializer::Some(owner) => owner.as_str(),
    //                                         _ => "unknown",
    //                                     }
    //                                 ).to_string()
    //                             ),
    //                             Span::styled(", Mint: ", Style::default().fg(Color::Yellow)),
    //                             Span::raw(b.mint.clone()),
    //                             Span::styled(", Amount: ", Style::default().fg(Color::Yellow)),
    //                             Span::raw(b.ui_token_amount.ui_amount_string.clone())
    //                         ]
    //                     )
    //                 );
    //             }
    //         }

    //         if let OptionSerializer::Some(post) = &meta.post_token_balances {
    //             lines.push(
    //                 Line::from(
    //                     Span::styled(
    //                         "Post Token Balances:",
    //                         Style::default().fg(Color::Cyan).bold()
    //                     )
    //                 )
    //             );
    //             for b in post {
    //                 lines.push(
    //                     Line::from(
    //                         vec![
    //                             Span::styled("   Account: ", Style::default().fg(Color::Yellow)),
    //                             Span::raw(
    //                                 (
    //                                     match &b.owner {
    //                                         OptionSerializer::Some(owner) => owner.as_str(),
    //                                         _ => "unknown",
    //                                     }
    //                                 ).to_string()
    //                             ),
    //                             Span::styled(", Mint: ", Style::default().fg(Color::Yellow)),
    //                             Span::raw(b.mint.clone()),
    //                             Span::styled(", Amount: ", Style::default().fg(Color::Yellow)),
    //                             Span::raw(b.ui_token_amount.ui_amount_string.clone())
    //                         ]
    //                     )
    //                 );
    //             }
    //         }
    //     }

    //     lines.push(
    //         Line::from(
    //             vec![
    //                 Span::styled(
    //                     "═══════════════════════════════════════════════════════════",
    //                     Style::default().fg(Color::DarkGray)
    //                 )
    //             ]
    //         )
    //     );
    // }

    let inner_area = block.inner(area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints(vec![Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(inner_area);

    
    
    frame.render_widget(
        Paragraph::new(lines.clone())
            .alignment(Alignment::Left)
            .block(
                Block::new()
                    .border_type(BorderType::Rounded)
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Green))
                    .style(Style::default())
                    .padding(Padding::top(2))
                    .title("Overview")
            ),
        layout[0]
    );
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Left)
            .block(
                Block::new()
                    .border_type(BorderType::Rounded)
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Red))
                    .style(Style::default())
                    .padding(Padding::top(2))
                    .title("Account's Input")
            ),
        layout[1]
    );
}

async fn parse_transaction(tx_sig: Signature) -> Result<EncodedConfirmedTransactionWithStatusMeta> {
    let client = RpcClient::new(String::from("https://api.devnet.solana.com"));

    let config = RpcTransactionConfig {
        encoding: Some(UiTransactionEncoding::JsonParsed),
        commitment: Some(CommitmentConfig::finalized()),
        max_supported_transaction_version: Some(0),
    };

    let transaction = client.get_transaction_with_config(&tx_sig, config).await?;
    Ok(transaction)
}

// fn to_display(tx: &EncodedConfirmedTransactionWithStatusMeta) -> TransactionDisplay {
//     let transaction_display = EncodedTransactionWithStatusMetaDisplay {
//         transaction: tx.transaction.transaction.clone(),
//         meta: tx.transaction.meta.clone(),
//         version: tx.transaction.version.clone(),
//     };

//     TransactionDisplay {
//         slot: tx.slot,
//         transaction: transaction_display,
//         block_time: tx.block_time,
//     }
// }

// fn calculate_layout(area: Rect) -> (Rect, Vec<Vec<Rect>>) {
//     let main_layout = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]);
//     let block_layout = Layout::vertical([Constraint::Max(4); 9]);
//     let [title_area, main_area] = main_layout.areas(area);
//     let main_areas = block_layout
//         .split(main_area)
//         .iter()
//         .map(|&area| {
//             Layout::horizontal([Constraint::Percentage(0), Constraint::Percentage(0)])
//                 .split(area)
//                 .to_vec()
//         })
//         .collect();
//     (title_area, main_areas)
// }

fn push_instruction_lines(lines: &mut Vec<Line>, inst: &UiInstruction, idx: usize) {
    lines.push(
        Line::from(
            vec![
                Span::styled(
                    format!("  ─ Instruction [{}]", idx + 1),
                    Style::default().fg(Color::Gray)
                )
            ]
        )
    );

    match inst {
        UiInstruction::Parsed(UiParsedInstruction::Parsed(parsed)) => {
            lines.push(
                Line::from(
                    vec![
                        Span::styled("Program: ", Style::default().fg(Color::Yellow)),
                        Span::raw(parsed.program.clone())
                    ]
                )
            );

            if let Some(instr_type) = parsed.parsed.get("type").and_then(|v| v.as_str()) {
                lines.push(
                    Line::from(
                        vec![
                            Span::styled("Type: ", Style::default().fg(Color::Cyan)),
                            Span::raw(instr_type.to_string())
                        ]
                    )
                );
            }

            if let Some(Value::Object(info)) = parsed.parsed.get("info") {
                for (key, val) in info {
                    lines.push(Line::from(format!("      {}: {}", key, val)));
                }
            }
        }

        UiInstruction::Parsed(UiParsedInstruction::PartiallyDecoded(partial)) => {
            lines.push(
                Line::from(
                    vec![
                        Span::styled("Program ID : ", Style::default().fg(Color::Blue)),
                        Span::raw(partial.program_id.clone())
                    ]
                )
            );
            lines.push(Line::from(format!("    Accounts: {:?}", partial.accounts)));
            lines.push(Line::from(format!("    Data: {}", partial.data)));
        }

        UiInstruction::Compiled(_) => {
            lines.push(Line::from(" Compiled instruction (no parse info)"));
        }

        _ => {}
    }
}

fn overview_tab(lines: &mut Vec<Line>, tx: &EncodedConfirmedTransactionWithStatusMeta) {
    if let EncodedTransaction::Json(ui_tx) = &tx.transaction.transaction {
        if let Some(sig) = ui_tx.signatures.first() {
            lines.push(
                Line::from(
                    vec![
                        Span::styled("Signature: ", Style::default().fg(Color::Green)),
                        Span::raw(sig.clone())
                    ]
                )
            );
        }
    }
    if let Some(bt) = tx.block_time {
        if let Some(dt) = NaiveDateTime::from_timestamp_opt(bt, 0) {
            lines.push(
                Line::from(
                    vec![
                        Span::styled("Block Time: ", Style::default().fg(Color::Cyan)),
                        Span::raw(Utc.from_utc_datetime(&dt).to_string())
                    ]
                )
            );
        }
    } else {
        lines.push(Line::from("Block Time: N/A"));
    }
    lines.push(
        Line::from(
            vec![
                Span::styled("Confirmation Status: ", Style::default().fg(Color::Cyan)),
                Span::raw("FINALIZED".to_string())
            ]
        )
    );
    lines.push(
        Line::from(
            vec![
                Span::styled("Slot: ", Style::default().fg(Color::Yellow)),
                Span::raw(tx.slot.to_string())
            ]
        )
    );

    if let EncodedTransaction::Json(ui_tx) = &tx.transaction.transaction {
        if let UiMessage::Parsed(msg) = &ui_tx.message {
            lines.push(
                Line::from(
                    vec![
                        Span::styled("Recent Blockhash: ", Style::default().fg(Color::Green)),
                        Span::raw(msg.recent_blockhash.to_string().clone())
                    ]
                )
            );
        }
    }

    if let Some(meta) = &tx.transaction.meta {
        lines.push(
            Line::from(format!("   Fee: {:.9} SOL", (meta.fee as f64) / (LAMPORTS_PER_SOL as f64)))
        );
        if let OptionSerializer::Some(cuc) = &meta.compute_units_consumed {
            lines.push(Line::from(format!("Compute Units consumed: {}", cuc)));
        }
        if let OptionSerializer::Some(cost_units) = &meta.cost_units {
            lines.push(Line::from(format!("Transaction Cost: {}", cost_units)));
        }
    }
    if let Some(TransactionVersion::Legacy(_version)) = &tx.transaction.version {
        lines.push(
            Line::from(
                vec![
                    Span::styled("Version: ", Style::default().fg(Color::Green)),
                    Span::raw("Legacy")
                ]
            )
        );
    }
}
