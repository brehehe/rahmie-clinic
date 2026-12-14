import { Money } from '@/components/shared/money';
import { Button } from '@/components/ui/button';
import { Modal } from '@/components/ui/modal';
import { formatDateId } from '@/lib/formatters';
import type { PosInvoiceRow } from '../types';

export function PosReceiptModal({
    open,
    onClose,
    invoice,
    branchName,
}: {
    open: boolean;
    onClose: () => void;
    invoice: PosInvoiceRow | null;
    branchName: string;
}) {
    if (!invoice) return null;

    const printReceipt = () => {
        const el = document.getElementById('pos-thermal-receipt-sheet');
        if (!el) return;
        const iframe = document.createElement('iframe');
        iframe.style.position = 'fixed';
        iframe.style.right = '0';
        iframe.style.bottom = '0';
        iframe.style.width = '0';
        iframe.style.height = '0';
        iframe.style.border = '0';
        document.body.appendChild(iframe);
        const doc = iframe.contentDocument || iframe.contentWindow?.document;
        if (!doc) {
            document.body.removeChild(iframe);
            return;
        }
        doc.open();
        doc.write(`<!doctype html>
<html>
<head>
<meta charset="utf-8" />
<title>Struk ${invoice.invoiceNumber}</title>
<style>
  @page { size: 80mm auto; margin: 4mm; }
  body { font-family: ui-monospace, SFMono-Regular, monospace; font-size: 11px; color: #000; margin: 0; }
  .flex { display: flex; justify-content: space-between; gap: 8px; }
  .text-center { text-align: center; }
  .font-bold, .font-semibold { font-weight: 700; }
  .border-b { border-bottom: 1px dashed #666; padding-bottom: 6px; margin-bottom: 6px; }
</style>
</head>
<body>${el.innerHTML}</body>
</html>`);
        doc.close();
        setTimeout(() => {
            iframe.contentWindow?.focus();
            iframe.contentWindow?.print();
            setTimeout(() => {
                if (document.body.contains(iframe)) document.body.removeChild(iframe);
            }, 1500);
        }, 120);
    };

    return (
        <Modal open={open} onClose={onClose} title="Struk Pembayaran Kasir">
            <div className="space-y-4">
                <div
                    id="pos-thermal-receipt-sheet"
                    className="rounded-lg border border-dashed border-[var(--color-border)] bg-[var(--color-surface)] p-4 font-mono text-xs"
                >
                    <div className="border-b border-dashed border-[var(--color-border)] pb-3 text-center">
                        <p className="text-sm font-bold text-[var(--color-text)]">RAHMIE CLINIC</p>
                        <p className="text-[var(--color-text-secondary)]">{branchName}</p>
                        <p className="mt-1 text-[11px]">{invoice.invoiceNumber}</p>
                        <p className="text-[11px] text-[var(--color-text-secondary)]">
                            {formatDateId(invoice.issuedAt)}
                        </p>
                    </div>

                    <div className="border-b border-dashed border-[var(--color-border)] py-2.5">
                        <p>
                            Pelanggan: <span className="font-semibold">{invoice.patientName}</span>
                        </p>
                        {invoice.patientCode && <p>No. RM: {invoice.patientCode}</p>}
                    </div>

                    <div className="space-y-1.5 border-b border-dashed border-[var(--color-border)] py-2.5">
                        {invoice.items.map((item) => (
                            <div key={item.id} className="flex justify-between gap-2">
                                <span className="truncate">
                                    {item.description} x{item.qty}
                                    {item.billingNote && (
                                        <span className="block text-xs whitespace-pre-wrap wrap-anywhere">
                                            {item.billingNote}
                                        </span>
                                    )}
                                </span>
                                <Money amount={item.lineTotal} className="shrink-0 tabular-nums" />
                            </div>
                        ))}
                    </div>

                    <div className="space-y-1 border-b border-dashed border-[var(--color-border)] py-2.5">
                        <div className="flex justify-between font-bold">
                            <span>TOTAL TAGIHAN</span>
                            <Money amount={invoice.grandTotal} />
                        </div>
                        <div className="flex justify-between">
                            <span>TERBAYAR</span>
                            <Money amount={invoice.paidAmount} />
                        </div>
                        <div className="flex justify-between">
                            <span>SISA</span>
                            <Money amount={invoice.remainingAmount} />
                        </div>
                    </div>

                    {invoice.payments.length > 0 && (
                        <div className="space-y-1 pt-2.5">
                            <p className="font-semibold">Rincian Pembayaran:</p>
                            {invoice.payments.map((p) => (
                                <div key={p.id} className="flex justify-between text-[11px]">
                                    <span>
                                        {p.paymentMethod === 'reward' ? 'Saldo Anggota' : p.paymentMethod.toUpperCase()}{' '}
                                        ({p.paymentNumber})
                                    </span>
                                    <Money amount={p.amount} />
                                </div>
                            ))}
                        </div>
                    )}
                </div>

                <div className="flex justify-end gap-2">
                    <Button variant="secondary" onClick={onClose}>
                        Tutup
                    </Button>
                    <Button onClick={printReceipt}>Cetak Struk</Button>
                </div>
            </div>
        </Modal>
    );
}
