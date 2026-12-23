import unittest
from zipfile import ZipFile

from verificar_hipotesis import ZIP, contar_ejecuciones, evaluar, referencia


class Predominio(unittest.TestCase):
    def test_serie_archivada(self):
        with ZipFile(ZIP) as archivo:
            filas = list(evaluar(archivo))
            self.assertEqual(sum(f["cpal"] for f in filas), 2)
            self.assertEqual(contar_ejecuciones(archivo, filas), (35, 36))

    def test_binomial(self):
        valor, inferior = referencia(36, 35)
        self.assertAlmostEqual(valor, 37 / 2**36, places=16)
        self.assertAlmostEqual(inferior, 0.8748838, places=7)
        self.assertEqual(referencia(36, 0), (1, 0))
