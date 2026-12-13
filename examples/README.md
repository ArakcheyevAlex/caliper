# Order checkout

Run `caliper check` from this directory. Caliper reads the local
[thresholds](pyproject.toml) and scans `app/` and `tests/` without installing
Pydantic or pytest. The limits are intentionally low to keep the example small.

| Rule | Why it fires |
| --- | --- |
| CAL001 | Three Python files share the [app directory](app/). |
| CAL002 | [schemas.py](app/schemas.py) has 13 lines, including blank lines. |
| CAL003 | [total_cents](app/services.py) takes eight lines to validate quantities, sum prices and add shipping. |
| CAL004 | [OrderLine](app/models.py) declares three dataclass fields. |
| CAL005 | [OrderReceipt](app/schemas.py) inherits two fields from OrderRequest and adds two more. |
| CAL006 | [test_shipping](tests/test_orders.py) branches on quantity to choose the expected total. |

Try `caliper check tests` to isolate the test finding. To remove it, iterate over
`(quantity, expected)` pairs such as `(1, 3000)` and `(2, 5000)` and use one
unconditional assertion. The loop itself is allowed.
