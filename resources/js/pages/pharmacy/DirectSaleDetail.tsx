import { OrderDetailView } from './components/OrderDetailView';
import type { PharmacyOrderDetailData } from './components/types';

export default function DirectSaleDetail({ order }: { order: PharmacyOrderDetailData }) {
    return (
        <OrderDetailView
            order={order}
            backHref="/pharmacy/direct-sales"
            backLabel="Daftar Penjualan"
            editHref={`/pharmacy/direct-sales/${order.id}/edit`}
            pageTitle="Detail Penjualan Langsung"
        />
    );
}
