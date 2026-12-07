function csvCell(value: string): string {
    const startsWithFormula = /^[\s\uFEFF]*[=+@-]/.test(value) || /^[\t\r\n]/.test(value);
    const isNegativeNumber = /^-\d+(?:\.\d+)?$/.test(value);
    const text = startsWithFormula && !isNegativeNumber ? `'${value}` : value;
    return `"${text.replace(/"/g, '""')}"`;
}

export function downloadCsv(filename: string, headers: string[], rows: string[][]): void {
    const csv = [headers, ...rows].map((row) => row.map(csvCell).join(',')).join('\r\n');
    const url = URL.createObjectURL(new Blob(['\uFEFF', csv], { type: 'text/csv;charset=utf-8' }));
    const link = document.createElement('a');
    link.href = url;
    link.download = filename;
    document.body.appendChild(link);
    link.click();
    link.remove();
    setTimeout(() => URL.revokeObjectURL(url), 0);
}
