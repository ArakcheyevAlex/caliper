from .models import OrderLine


def total_cents(lines: list[OrderLine]) -> int:
    subtotal = 0
    for line in lines:
        if line.quantity < 1:
            raise ValueError("Quantity must be positive")
        subtotal += line.quantity * line.unit_price_cents
    shipping = 0 if subtotal >= 5000 else 500
    return subtotal + shipping
