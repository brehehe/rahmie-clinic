import { OrderEditView } from './components/OrderEditView';
import type { DirectSaleCatalogData, PharmacyOrderDetailData } from './components/types';

export default function PharmacyOrderEdit({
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
            detailHref={`/pharmacy/orders/${order.id}`}
            pageTitle="Edit Order Apotek"
        />
    );
}
