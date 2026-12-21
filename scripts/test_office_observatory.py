import importlib.util
from pathlib import Path
import unittest

SPEC=importlib.util.spec_from_file_location("refresh_observatory",Path(__file__).with_name("refresh-observatory.py"))
module=importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(module)


class Tests(unittest.TestCase):
    def test_cost_rows_require_one_amount_and_currency(self):
        def response(rows, **rest):
            return {"properties":{"columns":[{"name":"PreTaxCost"},{"name":"Currency"}],"rows":rows,**rest}}
        self.assertEqual(module.cost_total(response([[0,"USD"]])), (0,"USD"))
        for malformed in (response([[1,"USD"],[2,"CAD"]]), response([[1,"usd"]]), response([[True,"USD"]]), response([[1,"USD"]],nextLink="pagination")):
            with self.assertRaises(ValueError):
                module.cost_total(malformed)

    def test_telemetry_requires_single_count_without_payload(self):
        table={"columns":[{"name":"count_"}],"rows":[[0]]}
        self.assertEqual(module.telemetry_total({"tables":[table]}),0)
        for malformed in ({"tables":[{**table,"rows":[[-1]]}]}, {"tables":[{**table,"columns":[{"name":"message"}]}]}, {"tables":[table,table]}):
            with self.assertRaises(ValueError):
                module.telemetry_total(malformed)
