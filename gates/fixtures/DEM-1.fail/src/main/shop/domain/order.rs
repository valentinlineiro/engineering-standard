pub fn city(order: &Order) -> &str {
    &order.buyer.address.city.name
}
