import { OrderDetailView } from './components/OrderDetailView';
import type { PharmacyOrderDetailData } from './components/types';

export default function HandoverDetail({ order }: { order: PharmacyOrderDetailData }) {
    return (
        <OrderDetailView
            order={order}
            backHref="/pharmacy/handovers"
            backLabel="Daftar Serah Terima"
            pageTitle="Detail Serah Terima Obat"
        />
    );
}
