import unittest
from zipfile import ZipFile

from verificar_hipotesis import ZIP, contraste, evaluar, pruebas


class Student(unittest.TestCase):
    def test_serie_archivada(self):
        with ZipFile(ZIP) as archivo:
            filas = list(evaluar(archivo))
            serie = list(pruebas(archivo, filas))
        self.assertEqual(len(serie), 12)
        self.assertEqual(sum(r[4] for r in serie), 2)
        self.assertAlmostEqual(max(r[3][1] for r in serie), 1.9988967165371563e-5, places=14)
        self.assertAlmostEqual(max(r[3][2] for r in serie), 6.984, places=3)

    def test_colas(self):
        self.assertAlmostEqual(contraste([79,80,81])[1], .5)
        self.assertAlmostEqual(contraste([78,79,80])[1]+contraste([80,81,82])[1], 1)
        self.assertIsNone(contraste([80]*3))
        with self.assertRaises(ValueError):
            contraste([79,80])
