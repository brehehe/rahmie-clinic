export interface PharmacyOrderItemDetail {
    id: string;
    productId: string;
    productName: string;
    qty: number;
    unitPrice: number;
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
    subtotal: number;
    status: string;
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
    items: PharmacyOrderItemDetail[];
    invoice: PharmacyInvoiceInfo | null;
    handover: PharmacyHandoverInfo | null;
    prescriptionNumber?: string | null;
    doctorName?: string | null;
    prescriptionNotes?: string | null;
    prescriptionItems?: PharmacyPrescriptionDetail[];
    visitTreatments?: PharmacyTreatmentDetail[];
}

export interface ProductCatalogOption {
    id: string;
    sku: string;
    name: string;
    unit: string;
    sellPrice: number;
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
