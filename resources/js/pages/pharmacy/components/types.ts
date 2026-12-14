export interface PharmacyOrderItemDetail {
    id: string;
    productId: string;
    productName: string;
    qty: number;
    unitPrice: number;
    availableStock?: number | null;
    prescriptionItemId?: string | null;
    ingredientPlan?: {
        ingredients: { productId: string; name: string; qty: number; strength?: string | null }[];
        approved: boolean;
    } | null;
    preparationDetails?: { dosageForm: string; dosageInstruction: string; notes: string | null } | null;
    subtotal: number;
}

export interface PharmacyInvoiceInfo {
    id: string;
    invoiceNumber: string;
    status: string;
    grandTotal: number;
    paidAmount: number;
}

export interface PharmacyHandoverInfo {
    handedOverByName: string;
    receivedByName: string;
    handedOverAt: string;
}

export interface PharmacyPrescriptionIngredient {
    productId: string | null;
    name: string;
    strength: string | null;
    qty: string | null;
    availableStock?: number | null;
    catalogPrice?: number | null;
}

export interface PharmacyPrescriptionDetail {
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
    ingredients: PharmacyPrescriptionIngredient[];
}

export interface PharmacyTreatmentDetail {
    id: string;
    treatmentName: string;
    qty: number;
    unitPrice: number;
    subtotal: number;
    status: string;
    billed: boolean;
}

export interface PharmacyVisitBilling {
    invoiceTotal: number;
    billedTreatmentTotal: number;
    billedPrescriptionTotal: number;
    otherTotal: number;
    unbilledTreatmentTotal: number;
    unbilledTreatmentCount: number;
}

export interface PharmacyOrderDetailData {
    id: string;
    billNumber: string;
    saleType: string;
    patientId: string | null;
    customerName: string;
    customerPhone: string | null;
    recommendedByEmployeeId: string | null;
    recommendedByName: string | null;
    subtotal: number;
    discountTotal: number;
    grandTotal: number;
    handoverStatus: string;
    createdAt: string;
    canEdit: boolean;
    canHandover: boolean;
    prescriptionConfirmed: boolean;
    items: PharmacyOrderItemDetail[];
    invoice: PharmacyInvoiceInfo | null;
    handover: PharmacyHandoverInfo | null;
    prescriptionNumber?: string | null;
    doctorName?: string | null;
    prescriptionNotes?: string | null;
    prescriptionItems?: PharmacyPrescriptionDetail[];
    visitTreatments?: PharmacyTreatmentDetail[];
    visitBilling?: PharmacyVisitBilling | null;
}

export interface ProductCatalogOption {
    id: string;
    sku: string;
    name: string;
    unit: string;
    sellPrice: number;
    availableStock: number;
}

export interface PatientOption {
    id: string;
    patient_code: string;
    name: string;
    phone: string | null;
}

export interface RecommenderOption {
    id: string;
    name: string;
    roleLabel: string;
}

export interface DirectSaleCatalogData {
    products: ProductCatalogOption[];
    patients: PatientOption[];
    recommenders: RecommenderOption[];
}
