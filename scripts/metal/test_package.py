"""Verify the exact installed profiles and the control and replay order."""
import unittest
from plans import package


class Package(unittest.TestCase):
    def test_given_two_installations_when_repeating_then_keep_every_cut(self):
        jobs = list(package.calls())
        self.assertEqual(package.TASK, 'EXE-02')
        self.assertEqual(package.EXAMPLE, 'check_package')
        for width in (64, 128, 256):
            commands = [(op, n) for op, n, w in jobs if w == width]
            self.assertEqual(commands[:9], [(14, 1)] * 3 + [(4, 1)] * 6)
            self.assertEqual(len(commands), 9 + 7 * 74)
            self.assertEqual(commands.count((4, 1)), 6 + 7 * 20)
            self.assertEqual(commands.count((14, 1)), 3 + 7 * 54)
            for i in range(10, len(commands), 74):
                self.assertEqual(commands[i-1:i+73], commands[9:83])

    def test_given_the_reserved_seed_when_checking_then_keep_the_control_separate(self):
        output = package.reference()
        self.assertEqual(output.count(b'seed=98711'), 3)
        self.assertEqual(output.count(b'payments=1'), 3)
        self.assertNotIn(b'98713', output)
