import unittest
from decimal import Decimal

from analizar_conjunta import clasificar, elegir, DURACIONES, verificar_duracion


class Conjunta(unittest.TestCase):
    def test_ambas_condiciones(self):
        self.assertEqual(clasificar(Decimal("80"), 0), "Bueno")
        for uso, errores in [("80.00001", 0), ("1", 2), ("95", 1)]:
            self.assertEqual(clasificar(Decimal(uso), errores), "No favorable")

    def test_duracion(self):
        filas = [dict(segundos=t, maximo=20, cpal=0) for t in DURACIONES]
        self.assertEqual(elegir(filas), 30)
        for i in (1, 2, 3):
            for campo, valor in (("maximo", 81), ("cpal", 1)):
                cambio = filas.copy()
                cambio[i] = dict(filas[i], **{campo: valor})
                self.assertEqual(elegir(cambio), 120)
        with self.assertRaises(ValueError):
            elegir(filas[:-1])
        verificar_duracion(1406, 1024, 30, "completa")
        with self.assertRaises(ValueError):
            verificar_duracion(1338, 1024, 30, "parcial")
