use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::PathBuf;

use laravel::db;
use laravel::queue::{Queueable, job};
use laravel::str::Uuid;
use laravel::time::{
    civil::DateTime,
    tz::{Offset, TimeZone},
};
use serde::{Deserialize, Serialize};

use crate::actions::pos::{PosReportRow, pos_report_rows};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportJobStatus {
    pub export_id: String,
    pub status: String,
    pub filename: String,
    pub rows: usize,
    pub error: Option<String>,
    /// Export owner; defaults to `None` for rows written before ownership tracking.
    #[serde(default, skip_serializing)]
    pub owner_id: Option<String>,
    #[serde(default, skip_serializing)]
    pub branch_id: Option<String>,
}

impl ExportJobStatus {
    pub fn is_owned_by(&self, user_id: &str) -> bool {
        self.owner_id.as_deref() == Some(user_id)
    }
}

pub fn export_dir() -> PathBuf {
    PathBuf::from("storage/app/pos_exports")
}

pub fn export_status_path(export_id: &str) -> PathBuf {
    export_dir().join(format!("{export_id}.json"))
}

pub fn export_pdf_path(export_id: &str) -> PathBuf {
    export_dir().join(format!("{export_id}.pdf"))
}

pub fn write_export_status(status: &ExportJobStatus) -> laravel::Result<()> {
    fs::create_dir_all(export_dir()).map_err(|_| laravel::abort(500))?;
    let json = serde_json::to_string(status).map_err(|_| laravel::abort(500))?;
    fs::write(export_status_path(&status.export_id), json).map_err(|_| laravel::abort(500))?;
    Ok(())
}

#[derive(Queueable)]
pub struct GeneratePosReportPdf {
    pub export_id: String,
    pub owner_id: String,
    pub branch_id: Option<Uuid>,
    pub report_key: String,
    pub title: String,
    pub subtitle: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub filename: String,
}

fn escape_pdf(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if ch.is_ascii() && !ch.is_control() {
            match ch {
                '\\' => out.push_str("\\\\"),
                '(' => out.push_str("\\("),
                ')' => out.push_str("\\)"),
                _ => out.push(ch),
            }
        } else {
            out.push(' ');
        }
    }
    out
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut res: String = s.chars().take(max_chars.saturating_sub(2)).collect();
    res.push_str("..");
    res
}

fn fmt_id_num(val: f64) -> String {
    let n = val.round() as i64;
    let s = n.abs().to_string();
    let mut out = String::new();
    for (idx, ch) in s.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    if n < 0 {
        out.push('-');
    }
    out.chars().rev().collect()
}

#[job]
impl GeneratePosReportPdf {
    pub async fn handle(self) -> laravel::Result<()> {
        let owner_id = Some(self.owner_id.clone());
        let branch_label = self.branch_id.map(|id| id.to_string());
        let _ = write_export_status(&ExportJobStatus {
            export_id: self.export_id.clone(),
            status: "processing".to_string(),
            filename: self.filename.clone(),
            rows: 0,
            error: None,
            owner_id: owner_id.clone(),
            branch_id: branch_label.clone(),
        });

        let result = self.build_pdf().await;
        match result {
            Ok(row_count) => {
                let _ = write_export_status(&ExportJobStatus {
                    export_id: self.export_id,
                    status: "ready".to_string(),
                    filename: self.filename,
                    rows: row_count,
                    error: None,
                    owner_id: owner_id.clone(),
                    branch_id: branch_label.clone(),
                });
            }
            Err(err) => {
                let _ = write_export_status(&ExportJobStatus {
                    export_id: self.export_id,
                    status: "failed".to_string(),
                    filename: self.filename,
                    rows: 0,
                    error: Some(err.to_string()),
                    owner_id: owner_id.clone(),
                    branch_id: branch_label.clone(),
                });
            }
        }

        Ok(())
    }
}

impl GeneratePosReportPdf {
    async fn build_pdf(&self) -> laravel::Result<usize> {
        fs::create_dir_all(export_dir()).map_err(|_| laravel::abort(500))?;

        let jakarta = TimeZone::get("Asia/Jakarta").map_err(|_| laravel::abort(500))?;
        let report_query = pos_report_rows(
            self.branch_id,
            &self.report_key,
            self.start_date.as_deref(),
            self.end_date.as_deref(),
        )?
        .order_by(db::col("invoices.issued_at").desc())
        .order_by(db::col("invoices.id").desc());
        let chunk_size: u64 = 5_000;
        let max_pdf_rows: usize = 100_000;
        let mut cursor: Option<(DateTime, Uuid)> = None;

        let page_width = 842.0_f64;
        let page_height = 595.0_f64;
        let margin_x = 32.0_f64;
        let usable_w = page_width - margin_x * 2.0;
        let col_widths = [36.0, 105.0, 130.0, 95.0, 75.0, 95.0, 90.0, 152.0];
        let col_headers = [
            "NO",
            "PAYMENT DATE",
            "BILLING NO.",
            "TOTAL BILLING",
            "DISCOUNT",
            "NET SALES",
            "PAYMENT",
            "NOTE / PASIEN",
        ];

        let mut pages: Vec<String> = Vec::new();
        let mut ops = String::new();
        let mut y = page_height - 40.0;
        let mut total_rows: usize = 0;

        let push_header = |ops: &mut String, y: &mut f64, title: &str, subtitle: &str| {
            *y = page_height - 40.0;
            ops.push_str(&format!(
                "BT /F2 13 Tf {margin_x} {y} Td ({}) Tj ET\n",
                escape_pdf(title)
            ));
            *y -= 15.0;
            ops.push_str(&format!(
                "BT /F1 8.5 Tf {margin_x} {y} Td ({}) Tj ET\n",
                escape_pdf(subtitle)
            ));
            *y -= 18.0;
            let hdr_h = 20.0;
            ops.push_str(&format!(
                "0.88 0.90 0.93 rg {margin_x} {} {usable_w} {hdr_h} re f\n",
                *y - hdr_h + 5.0
            ));
            ops.push_str(&format!(
                "0.55 0.60 0.67 RG 0.5 w {margin_x} {} {usable_w} {hdr_h} re S\n0 0 0 rg\n",
                *y - hdr_h + 5.0
            ));
            let mut x = margin_x;
            for (idx, h) in col_headers.iter().enumerate() {
                let w = col_widths[idx];
                ops.push_str(&format!(
                    "BT /F2 8 Tf {} {} Td ({}) Tj ET\n",
                    x + 4.0,
                    *y - 9.0,
                    escape_pdf(h)
                ));
                x += w;
            }
            *y -= hdr_h;
        };

        push_header(&mut ops, &mut y, &self.title, &self.subtitle);

        loop {
            let mut query = report_query.clone();
            if let Some((issued_at, id)) = cursor {
                query = query.filter(db::raw!("(invoices.issued_at, invoices.id) < ({issued_at}, {id})"));
            }
            let chunk = query.limit(chunk_size).get::<PosReportRow>().await?;
            let Some(last) = chunk.last() else {
                break;
            };
            cursor = Some((Offset::UTC.to_datetime(last.issued_at), last.id));
            let chunk_len = chunk.len();

            for inv in chunk {
                let issued_str = inv
                    .issued_at
                    .to_zoned_datetime(jakarta.clone())
                    .strftime("%Y-%m-%d %H:%M")
                    .to_string();
                total_rows += 1;
                if y - 16.0 < 34.0 {
                    pages.push(std::mem::take(&mut ops));
                    push_header(&mut ops, &mut y, &self.title, &self.subtitle);
                }

                let grand = inv.grand_total;
                let disc = inv.discount_total;
                let paid = inv.paid_amount;
                let net = (grand - disc).max(0.0);

                let row_h = 16.0;
                ops.push_str(&format!(
                    "0.78 0.80 0.84 RG 0.4 w {margin_x} {} {usable_w} {row_h} re S\n0.08 0.10 0.14 rg\n",
                    y - row_h + 5.0
                ));

                let cells = [
                    total_rows.to_string(),
                    issued_str,
                    truncate_str(&inv.invoice_number, 22),
                    fmt_id_num(grand),
                    fmt_id_num(disc),
                    fmt_id_num(net),
                    fmt_id_num(paid),
                    truncate_str(&inv.patient_name, 28),
                ];

                let mut x = margin_x;
                for (cidx, val) in cells.iter().enumerate() {
                    let w = col_widths[cidx];
                    let text_x = if matches!(cidx, 3..=6) {
                        (x + w - (val.len() as f64 * 4.3) - 5.0).max(x + 4.0)
                    } else {
                        x + 4.0
                    };
                    ops.push_str(&format!(
                        "BT /F1 8 Tf {text_x:.1} {} Td ({}) Tj ET\n",
                        y - 8.0,
                        escape_pdf(val)
                    ));
                    x += w;
                }
                y -= row_h;

                if total_rows >= max_pdf_rows {
                    break;
                }
            }

            if total_rows >= max_pdf_rows || (chunk_len as u64) < chunk_size {
                break;
            }
        }

        if !ops.is_empty() {
            pages.push(ops);
        }

        // Write valid PDF 1.4 directly to file using BufWriter
        let pdf_path = export_pdf_path(&self.export_id);
        let file = File::create(&pdf_path).map_err(|_| laravel::abort(500))?;
        let mut writer = BufWriter::new(file);

        let mut offsets: Vec<usize> = vec![0];
        let mut written: usize = 0;

        let header = b"%PDF-1.4\n";
        writer.write_all(header).map_err(|_| laravel::abort(500))?;
        written += header.len();

        let page_count = pages.len();
        let page_obj_ids: Vec<usize> = (0..page_count).map(|i| 5 + i * 2).collect();
        let kids_str = page_obj_ids
            .iter()
            .map(|id| format!("{id} 0 R"))
            .collect::<Vec<_>>()
            .join(" ");

        let fixed_objs = [
            "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n".to_string(),
            format!("2 0 obj\n<< /Type /Pages /Kids [{kids_str}] /Count {page_count} >>\nendobj\n"),
            "3 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n".to_string(),
            "4 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>\nendobj\n".to_string(),
        ];

        for obj in &fixed_objs {
            offsets.push(written);
            writer.write_all(obj.as_bytes()).map_err(|_| laravel::abort(500))?;
            written += obj.len();
        }

        for (i, stream) in pages.iter().enumerate() {
            let page_id = 5 + i * 2;
            let content_id = page_id + 1;
            let page_obj = format!(
                "{page_id} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 842 595] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content_id} 0 R >>\nendobj\n"
            );
            offsets.push(written);
            writer.write_all(page_obj.as_bytes()).map_err(|_| laravel::abort(500))?;
            written += page_obj.len();

            let content_obj = format!(
                "{content_id} 0 obj\n<< /Length {} >>\nstream\n{}\nendstream\nendobj\n",
                stream.len(),
                stream
            );
            offsets.push(written);
            writer
                .write_all(content_obj.as_bytes())
                .map_err(|_| laravel::abort(500))?;
            written += content_obj.len();
        }

        let xref_pos = written;
        let total_objs = offsets.len();
        let mut xref = format!("xref\n0 {total_objs}\n0000000000 65535 f \n");
        for off in offsets.iter().skip(1) {
            xref.push_str(&format!("{off:010} 00000 n \n"));
        }
        xref.push_str(&format!(
            "trailer\n<< /Size {total_objs} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF"
        ));
        writer.write_all(xref.as_bytes()).map_err(|_| laravel::abort(500))?;
        writer.flush().map_err(|_| laravel::abort(500))?;

        Ok(total_rows)
    }
}
