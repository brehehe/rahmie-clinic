import { OrderEditView } from './components/OrderEditView';
import type { DirectSaleCatalogData, PharmacyOrderDetailData } from './components/types';

export default function DirectSaleEdit({
    order,
    catalog,
}: {
    order: PharmacyOrderDetailData;
    catalog: DirectSaleCatalogData;
}) {
    return (
        <OrderEditView
            order={order}
            catalog={catalog}
            detailHref={`/pharmacy/direct-sales/${order.id}`}
            pageTitle="Edit Penjualan Langsung"
        />
    );
}
