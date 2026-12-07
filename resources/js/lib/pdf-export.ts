export interface PdfTableColumn {
    header: string;
    width: number;
    align?: 'left' | 'right' | 'center';
}

function escapePdfText(input: string): string {
    return input
        .replace(/[^\x20-\x7E]/g, ' ')
        .replace(/\\/g, '\\\\')
        .replace(/\(/g, '\\(')
        .replace(/\)/g, '\\)');
}

function truncateText(text: string, maxChars: number): string {
    if (text.length <= maxChars) return text;
    return `${text.slice(0, Math.max(1, maxChars - 2))}..`;
}

const winAnsiDecoder = new TextDecoder('windows-1252');
const winAnsi = new Map(
    Array.from({ length: 128 }, (_, index) => {
        const byte = index + 128;
        return [winAnsiDecoder.decode(Uint8Array.of(byte)), byte] as const;
    }),
);

function encodeTableText(text: string): string {
    return Array.from(text, (character) => {
        if (character === '\\' || character === '(' || character === ')') return `\\${character}`;
        if (character >= ' ' && character <= '~') return character;
        const byte = winAnsi.get(character);
        return byte === undefined ? '?' : `\\${byte.toString(8)}`;
    }).join('');
}

function wrapTableText(text: string, width: number): string[] {
    const maxChars = Math.max(1, Math.floor((width - 8) / 5.2));
    return text
        .normalize('NFC')
        .split(/\r?\n/)
        .flatMap((line) => {
            const chars = Array.from(line.replace(/\t/g, ' '));
            return Array.from({ length: Math.max(1, Math.ceil(chars.length / maxChars)) }, (_, index) =>
                chars.slice(index * maxChars, (index + 1) * maxChars).join(''),
            );
        });
}

export function downloadTablePdf({
    filename,
    title,
    subtitle,
    columns,
    rows,
}: {
    filename: string;
    title: string;
    subtitle: string;
    columns: PdfTableColumn[];
    rows: string[][];
}): void {
    const pageWidth = 842;
    const pageHeight = 595;
    const marginX = 32;
    const lineHeight = 10;
    const rowPadding = 8;
    const bottomMargin = 36;
    const usableWidth = pageWidth - marginX * 2;
    const totalColWidth = columns.reduce((sum, column) => sum + column.width, 0);
    const scaledCols = columns.map((column) => ({
        ...column,
        width: (column.width / totalColWidth) * usableWidth,
    }));
    const header = scaledCols.map((column) => wrapTableText(column.header, column.width));
    const measurement = document.createElement('canvas').getContext?.('2d');
    const pages: string[] = [];
    let ops: string[] = [];
    let y = 0;

    const drawRow = (cells: string[][], offset: number, count: number, isHeader: boolean) => {
        const height = count * lineHeight + rowPadding;
        const bottom = y - height;
        if (isHeader) ops.push(`0.88 0.90 0.93 rg ${marginX} ${bottom} ${usableWidth} ${height} re f`);
        ops.push(`0.75 0.78 0.82 RG 0.4 w ${marginX} ${bottom} ${usableWidth} ${height} re S`);
        ops.push('0.08 0.10 0.14 rg');

        let x = marginX;
        scaledCols.forEach((column, index) => {
            cells[index]?.slice(offset, offset + count).forEach((text, line) => {
                if (measurement) measurement.font = isHeader ? 'bold 8px Arial' : '8px Arial';
                const measuredWidth = measurement?.measureText(text).width ?? Array.from(text).length * 5.2;
                const alignment = isHeader ? 'left' : column.align;
                const alignOffset =
                    alignment === 'right'
                        ? column.width - measuredWidth - 4
                        : alignment === 'center'
                          ? (column.width - measuredWidth) / 2
                          : 0;
                const textX = x + Math.max(4, alignOffset);
                const font = isHeader ? 'F2' : 'F1';
                const width = Math.max(1, x + column.width - textX - 3);
                const scale = measuredWidth === 0 ? 100 : Math.min(100, Math.floor((width / measuredWidth) * 100));
                ops.push(
                    `BT /${font} 8 Tf ${scale} Tz ${textX.toFixed(2)} ${y - 10 - line * lineHeight} Td (${encodeTableText(text)}) Tj ET`,
                );
            });
            x += column.width;
            if (x < marginX + usableWidth - 1) {
                ops.push(`${x.toFixed(2)} ${y} m ${x.toFixed(2)} ${bottom} l S`);
            }
        });
        y = bottom;
    };

    const startPage = () => {
        if (ops.length > 0) pages.push(ops.join('\n'));
        ops = [];
        y = pageHeight - 40;
        ops.push(`BT /F2 13 Tf ${marginX} ${y} Td (${encodeTableText(title)}) Tj ET`);
        y -= 15;
        for (const line of wrapTableText(subtitle, usableWidth)) {
            ops.push(`BT /F1 8.5 Tf ${marginX} ${y} Td (${encodeTableText(line)}) Tj ET`);
            y -= lineHeight;
        }
        y -= 8;
        drawRow(header, 0, Math.max(1, ...header.map((lines) => lines.length)), true);
    };

    startPage();
    for (const row of rows) {
        const cells = scaledCols.map((column, index) => wrapTableText(row[index] ?? '', column.width));
        const lineCount = Math.max(1, ...cells.map((lines) => lines.length));
        let offset = 0;
        while (offset < lineCount) {
            const available = Math.floor((y - bottomMargin - rowPadding) / lineHeight);
            if (available < 1) {
                startPage();
                continue;
            }
            const take = Math.min(available, lineCount - offset);
            drawRow(cells, offset, take, false);
            offset += take;
        }
    }
    pages.push(ops.join('\n'));
    buildAndDownloadPdf(pages, pageWidth, pageHeight, filename);
}

export interface PurchaseOrderPdfData {
    poNumber: string;
    status: string;
    warehouseName: string;
    supplierName: string;
    supplierPhone?: string | null;
    supplierAddress?: string | null;
    orderedByName: string;
    createdAt: string;
    expectedDate?: string | null;
    paymentTerms?: string | null;
    notes?: string | null;
    subtotal: number;
    discountAmount: number;
    taxPercent: number;
    taxAmount: number;
    shippingCost: number;
    totalAmount: number;
    items: Array<{
        sku: string;
        productName: string;
        unit: string;
        qty: number;
        unitCost: number;
        discountAmount: number;
        subtotal: number;
    }>;
}

function fmtRp(val: number): string {
    return `Rp ${Math.round(val).toLocaleString('id-ID')}`;
}

export function downloadPurchaseOrderPdf(po: PurchaseOrderPdfData): void {
    const pageWidth = 595;
    const pageHeight = 842;
    const marginX = 36;
    const usableWidth = pageWidth - marginX * 2;
    const ops: string[] = [];
    let y = pageHeight - 44;

    // Header banner
    ops.push(`0.04 0.26 0.29 rg ${marginX} ${y - 42} ${usableWidth} 52 re f`);
    ops.push('1 1 1 rg');
    ops.push(`BT /F2 15 Tf ${marginX + 14} ${y - 14} Td (RAHMIE CLINIC) Tj ET`);
    ops.push(`BT /F1 8.5 Tf ${marginX + 14} ${y - 28} Td (Dokumen Resmi Purchase Order / Pesanan Pembelian) Tj ET`);
    ops.push(`BT /F2 13 Tf ${pageWidth - marginX - 155} ${y - 16} Td (PURCHASE ORDER) Tj ET`);
    ops.push(`BT /F1 9 Tf ${pageWidth - marginX - 155} ${y - 30} Td (${escapePdfText(po.poNumber)}) Tj ET`);
    y -= 62;

    // Info blocks
    ops.push('0.10 0.12 0.16 rg');
    ops.push(`BT /F2 9 Tf ${marginX} ${y} Td (Kepada Supplier:) Tj ET`);
    ops.push(`BT /F2 9 Tf ${marginX + 275} ${y} Td (Detail Pesanan:) Tj ET`);
    y -= 14;
    ops.push(`BT /F2 10 Tf ${marginX} ${y} Td (${escapePdfText(po.supplierName)}) Tj ET`);
    ops.push(`BT /F1 8.5 Tf ${marginX + 275} ${y} Td (Gudang Tujuan: ${escapePdfText(po.warehouseName)}) Tj ET`);
    y -= 12;
    ops.push(`BT /F1 8.5 Tf ${marginX} ${y} Td (Telp: ${escapePdfText(po.supplierPhone ?? '-')}) Tj ET`);
    ops.push(`BT /F1 8.5 Tf ${marginX + 275} ${y} Td (Tanggal PO: ${escapePdfText(po.createdAt.slice(0, 10))}) Tj ET`);
    y -= 12;
    ops.push(
        `BT /F1 8.5 Tf ${marginX} ${y} Td (Alamat: ${escapePdfText(truncateText(po.supplierAddress ?? '-', 46))}) Tj ET`,
    );
    ops.push(
        `BT /F1 8.5 Tf ${marginX + 275} ${y} Td (Termin: ${escapePdfText(po.paymentTerms ?? 'Cash / COD')} | Est. Kirim: ${escapePdfText(po.expectedDate ?? '-')}) Tj ET`,
    );
    y -= 20;

    // Items table header
    const cols = [
        { header: 'No', width: 24, align: 'center' as const },
        { header: 'SKU', width: 65, align: 'left' as const },
        { header: 'Nama Produk', width: 174, align: 'left' as const },
        { header: 'Qty', width: 48, align: 'right' as const },
        { header: 'Harga Beli', width: 70, align: 'right' as const },
        { header: 'Diskon', width: 62, align: 'right' as const },
        { header: 'Subtotal', width: 80, align: 'right' as const },
    ];
    const headerH = 20;
    ops.push(`0.90 0.93 0.95 rg ${marginX} ${y - headerH + 5} ${usableWidth} ${headerH} re f`);
    ops.push(`0.55 0.60 0.67 RG 0.5 w ${marginX} ${y - headerH + 5} ${usableWidth} ${headerH} re S`);
    ops.push('0 0 0 rg');
    let cx = marginX;
    for (const c of cols) {
        ops.push(`BT /F2 8 Tf ${cx + 4} ${y - 9} Td (${escapePdfText(c.header)}) Tj ET`);
        cx += c.width;
    }
    y -= headerH;

    // Items rows
    const rowH = 18;
    po.items.forEach((it, idx) => {
        if (y - rowH < 140) return;
        ops.push(`0.80 0.83 0.87 RG 0.4 w ${marginX} ${y - rowH + 5} ${usableWidth} ${rowH} re S`);
        ops.push('0.10 0.12 0.16 rg');
        const cells = [
            String(idx + 1),
            it.sku,
            it.productName,
            `${it.qty} ${it.unit}`,
            fmtRp(it.unitCost),
            fmtRp(it.discountAmount),
            fmtRp(it.subtotal),
        ];
        let rx = marginX;
        cols.forEach((c, ci) => {
            const txt = truncateText(cells[ci] ?? '', Math.max(4, Math.floor((c.width - 8) / 4.3)));
            const approxW = txt.length * 4.2;
            let tx = rx + 4;
            if (c.align === 'right') tx = Math.max(rx + 4, rx + c.width - approxW - 4);
            else if (c.align === 'center') tx = Math.max(rx + 4, rx + (c.width - approxW) / 2);
            ops.push(`BT /F1 8 Tf ${tx.toFixed(2)} ${y - 9} Td (${escapePdfText(txt)}) Tj ET`);
            rx += c.width;
        });
        y -= rowH;
    });

    y -= 14;

    // Summary box on right
    const sumX = marginX + usableWidth - 220;
    const summaryLines: Array<[string, string, boolean]> = [
        ['Subtotal Item', fmtRp(po.subtotal), false],
        ['Diskon PO', `- ${fmtRp(po.discountAmount)}`, false],
        [`PPN (${po.taxPercent}%)`, fmtRp(po.taxAmount), false],
        ['Ongkos Kirim', fmtRp(po.shippingCost), false],
        ['GRAND TOTAL', fmtRp(po.totalAmount), true],
    ];
    for (const [label, val, bold] of summaryLines) {
        const font = bold ? '/F2 10' : '/F1 8.5';
        ops.push(`BT ${font} Tf ${sumX} ${y} Td (${escapePdfText(label)}) Tj ET`);
        ops.push(`BT ${font} Tf ${sumX + 125} ${y} Td (${escapePdfText(val)}) Tj ET`);
        y -= bold ? 16 : 13;
    }

    if (po.notes) {
        y -= 6;
        ops.push(`BT /F2 8.5 Tf ${marginX} ${y} Td (Catatan:) Tj ET`);
        y -= 12;
        ops.push(`BT /F1 8.5 Tf ${marginX} ${y} Td (${escapePdfText(truncateText(po.notes, 95))}) Tj ET`);
    }

    // Signature block
    const sigY = Math.min(y - 34, 120);
    ops.push(`BT /F1 8.5 Tf ${marginX} ${sigY} Td (Dibuat Oleh,) Tj ET`);
    ops.push(`BT /F1 8.5 Tf ${marginX + 340} ${sigY} Td (Disetujui / Supplier,) Tj ET`);
    ops.push(`BT /F2 8.5 Tf ${marginX} ${sigY - 42} Td (${escapePdfText(po.orderedByName)}) Tj ET`);
    ops.push(`BT /F1 8.5 Tf ${marginX + 340} ${sigY - 42} Td ((______________________)) Tj ET`);

    buildAndDownloadPdf([ops.join('\n')], pageWidth, pageHeight, `PO-${po.poNumber}.pdf`);
}

function buildAndDownloadPdf(pages: string[], pageWidth: number, pageHeight: number, filename: string): void {
    // Build PDF objects:
    // 1: Catalog, 2: Pages, 3: Font F1 (Helvetica), 4: Font F2 (Helvetica-Bold)
    // Then pairs of (Page, ContentStream)
    const objects: string[] = [];
    const pageObjIds: number[] = [];

    objects.push('1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n');
    objects.push(''); // placeholder for Pages (id 2)
    objects.push(
        '3 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>\nendobj\n',
    );
    objects.push(
        '4 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>\nendobj\n',
    );

    let nextId = 5;
    for (const streamContent of pages) {
        const pageId = nextId++;
        const contentId = nextId++;
        pageObjIds.push(pageId);

        objects.push(
            `${pageId} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${pageWidth} ${pageHeight}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents ${contentId} 0 R >>\nendobj\n`,
        );
        objects.push(
            `${contentId} 0 obj\n<< /Length ${streamContent.length} >>\nstream\n${streamContent}\nendstream\nendobj\n`,
        );
    }

    objects[1] = `2 0 obj\n<< /Type /Pages /Kids [${pageObjIds.map((id) => `${id} 0 R`).join(' ')}] /Count ${pageObjIds.length} >>\nendobj\n`;

    let pdf = '%PDF-1.4\n';
    const offsets: number[] = [0];
    for (const obj of objects) {
        offsets.push(pdf.length);
        pdf += obj;
    }

    const xrefPos = pdf.length;
    pdf += `xref\n0 ${objects.length + 1}\n`;
    pdf += '0000000000 65535 f \n';
    for (let i = 1; i < offsets.length; i++) {
        pdf += `${String(offsets[i]).padStart(10, '0')} 00000 n \n`;
    }
    pdf += `trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${xrefPos}\n%%EOF`;

    const blob = new Blob([pdf], { type: 'application/pdf' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = filename.endsWith('.pdf') ? filename : `${filename}.pdf`;
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    URL.revokeObjectURL(url);
}
