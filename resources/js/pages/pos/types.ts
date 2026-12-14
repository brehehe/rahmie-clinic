export interface PosInvoiceItemRow {
    id: string;
    sourceId: string;
    compoundQuantityLimit?: number | null;
    prescribedQuantity?: number | null;
    invoiceNumber?: string;
    pharmacyOrderId?: string | null;
    catalogProductId?: string | null;
    requiresPrescription?: boolean;
    itemType: string;
    description: string;
    qty: number;
    unitPrice: number;
    discountAmount: number;
    discountLabel?: string | null;
    lineTotal: number;
    isCompounded?: boolean;
    detailSubtitle?: string | null;
    billingNote?: string | null;
    prescriptionItem?: PosPrescriptionItemSummary | null;
    ingredientPlan?: { ingredients: { productId: string; name: string; qty: number }[]; approved: boolean } | null;
}

export interface PosPaymentRow {
    id: string;
    paymentNumber: string;
    paymentMethod: string;
    amount: number;
    cashReceived: number | null;
    changeAmount: number;
    referenceNo: string | null;
    paidAt: string;
}

export interface PosDepositOption {
    id: string;
    label: string;
    serviceType: string;
    balance: number;
    remainingQty: number;
    plannedForVisit?: boolean;
    plannedQty?: number | null;
}

export interface PosPrescriptionIngredient {
    productId: string | null;
    name: string;
    strength: string | null;
    qty: string | null;
}

export interface PosPrescriptionItemSummary {
    id: string;
    productName: string;
    qty: number;
    dosageInstruction: string;
    notes: string | null;
    isCompounded: boolean;
    racikanGroup: string | null;
    dosageForm: string | null;
    dosePerUnit: string | null;
    frequency: string | null;
    route: string | null;
    durationDays: number | null;
    ingredients: PosPrescriptionIngredient[];
}

export interface PosPrescriptionSummary {
    prescriptionNumber: string;
    doctorName: string;
    notes: string | null;
    items: PosPrescriptionItemSummary[];
}

export interface PosTreatmentSummary {
    id: string;
    orderNumber: string;
    treatmentName: string;
    qty: number;
    status: string;
    executorName: string | null;
    instructions: string | null;
    subtotal: number;
    unitPrice?: number;
}

export interface PosInvoiceRow {
    poliName: string | null;
    id: string;
    invoiceNumber: string;
    patientId: string | null;
    patientName: string;
    patientCode: string | null;
    patientPhone: string | null;
    subtotal: number;
    discountTotal: number;
    discountReason: string | null;
    taxTotal: number;
    grandTotal: number;
    paidAmount: number;
    remainingAmount: number;
    itemsEditable: boolean;
    status: string;
    issuedAt: string;
    items: PosInvoiceItemRow[];
    relatedInvoiceItems?: PosInvoiceItemRow[];
    pharmacyOrders?: {
        id: string;
        billNumber: string;
        saleType: string;
        editable: boolean;
        prescriptionConfirmed: boolean;
    }[];
    visitBilling?: {
        invoiceTotal: number;
        billedTreatmentTotal: number;
        billedPrescriptionTotal: number;
        otherTotal: number;
        unbilledTreatmentTotal: number;
        unbilledTreatmentCount: number;
    } | null;
    payments: PosPaymentRow[];
    deposits: PosDepositOption[];
    reward: { balance: number; maxAmount: number } | null;
    prescription?: PosPrescriptionSummary | null;
    visitTreatments?: PosTreatmentSummary[];
}

export interface PosSessionInfo {
    id: string;
    openedAt: string;
    openingCash: number;
    cashCollected: number;
    cashRefunded: number;
    nonCashCollected: number;
    expectedCash: number;
}

export interface PosSessionHistoryRow {
    id: string;
    cashierName: string;
    openedAt: string;
    closedAt: string | null;
    openingCash: number;
    expectedCash: number | null;
    actualCash: number | null;
    varianceAmount: number | null;
    varianceReason: string | null;
    status: string;
}

export interface PosCatalogItem {
    id: string;
    code: string;
    name: string;
    kind: string;
    price: number;
    stock: number | null;
}

export interface PosPatientOption {
    id: string;
    patientCode: string;
    name: string;
    phone: string | null;
}

export interface PosMethodRecapRow {
    paymentMethod: string;
    txCount: number;
    totalAmount: number;
}

export interface PosProductSalesRow {
    description: string;
    itemType: string;
    totalQty: number;
    totalAmount: number;
}

export interface PosCommissionRow {
    billNumber: string;
    recommenderName: string;
    customerName: string;
    grandTotal: number;
    handoverStatus: string;
    createdAt: string;
}

export interface PosSummary {
    waitingCount: number;
    partialCount: number;
    paidCount: number;
    totalCollected: number;
}

export interface PosPagination {
    page: number;
    perPage: number;
    hasMore: boolean;
}

export interface PosBillingFilters {
    search: string | null;
    status: string | null;
    start_date: string | null;
    end_date: string | null;
    poli: string | null;
    source: string | null;
}

export interface PosPageProps {
    invoices: PosInvoiceRow[];
    pagination: PosPagination;
    activeSession: PosSessionInfo | null;
    sessionsHistory: PosSessionHistoryRow[];
    catalogItems: PosCatalogItem[];
    patients: PosPatientOption[];
    methodRecap: PosMethodRecapRow[];
    productSales: PosProductSalesRow[];
    commissions: PosCommissionRow[];
    summary: PosSummary;
    branchName: string;
    cashierName: string;
    filters: PosBillingFilters;
    billingPolis: string[];
}

export type PosWindowKey =
    | 'cashier'
    | 'daily-report'
    | 'shift-list'
    | 'printer-manager'
    | 'master-pos'
    | 'report-sales'
    | 'report-recap'
    | 'report-discount'
    | 'report-ssr'
    | 'report-cancel'
    | 'report-product'
    | 'report-commission'
    | 'report-commission-recap';
