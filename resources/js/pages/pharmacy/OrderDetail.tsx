import { OrderDetailView } from './components/OrderDetailView';
import type { PharmacyOrderDetailData } from './components/types';

export default function PharmacyOrderDetail({ order }: { order: PharmacyOrderDetailData }) {
    return (
        <OrderDetailView
            order={order}
            backHref="/pharmacy/orders"
            backLabel="Daftar Order"
            editHref={`/pharmacy/orders/${order.id}/edit`}
            pageTitle="Detail Order Apotek"
        />
    );
}
