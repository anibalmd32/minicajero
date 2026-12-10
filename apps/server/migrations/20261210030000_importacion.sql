ALTER TABLE business_events DROP CONSTRAINT business_events_type_check;

ALTER TABLE business_events ADD CONSTRAINT business_events_type_valid CHECK (type IN (
    'stock.moved', 'product.changed', 'invoice.created', 'invoice.voided', 'payment.created',
    'payment.deleted', 'customer.changed', 'rate.changed', 'settings.changed', 'device.linked',
    'device.revoked', 'data.imported'
));
