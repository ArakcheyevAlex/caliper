from app.models import OrderLine
from app.services import total_cents


def test_shipping():
    for quantity in (1, 2):
        total = total_cents([OrderLine("mug", quantity, 2500)])
        if quantity == 1:
            assert total == 3000
        else:
            assert total == 5000
