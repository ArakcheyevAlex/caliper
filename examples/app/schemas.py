from pydantic import BaseModel

from .models import OrderLine


class OrderRequest(BaseModel):
    customer_id: str
    lines: list[OrderLine]


class OrderReceipt(OrderRequest):
    order_id: str
    total_cents: int
