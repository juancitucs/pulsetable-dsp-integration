import unittest
from decimal import Decimal
from io import BytesIO
from zipfile import ZipFile

from evaluar_serie import evaluar, nivel, porcentaje


class Evaluacion(unittest.TestCase):
    def test_limites_sin_redondear(self):
        self.assertEqual(nivel(porcentaje(Decimal("800"), 48, 48000)), "Bueno")
        self.assertEqual(nivel(porcentaje(Decimal("800.001"), 48, 48000)), "No favorable")
        self.assertEqual(porcentaje(Decimal("1000"), 48, 48000), 100)

    def test_normalizacion_por_bloque(self):
        self.assertEqual(porcentaje(Decimal("1000"), 128, 48000), Decimal("37.5"))
        self.assertEqual(porcentaje(Decimal("1000"), 256, 48000), Decimal("18.75"))

    def test_datos_invalidos(self):
        for valor in ("NaN", "Infinity", "-1"):
            with self.assertRaises(ValueError):
                porcentaje(Decimal(valor), 128, 48000)
        with ZipFile(BytesIO(), "w") as vacio, self.assertRaises(ValueError):
            list(evaluar(vacio))
