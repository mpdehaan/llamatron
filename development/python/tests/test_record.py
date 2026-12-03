# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
"""The recorder's set-up of a take: which channel each track plays on, and the instruments it gives the set's copy."""

import copy
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))

import record  # noqa: E402

PORT = 'IAC Driver Bus 1'
LEAD_CHANNEL = 2
BASS_SOUND = {'device': '*FluidSynth', 'gm_sound': 33}
LEAD_RECORDED = {'device': PORT, 'channel': LEAD_CHANNEL}
# A set of one song whose bass plays through FluidSynth and whose lead has no instrument.
TWO_TRACK_SET = {
    'songs': [{'name': 'song', 'tracks': [{'name': 'bass', 'instrument': BASS_SOUND}, {'name': 'lead'}]}],
}


class TestTakeSetUp(unittest.TestCase):

    def test_tracks_go_on_channels_in_order_unless_assigned(self):
        tracks = ['bass', 'lead']
        self.assertEqual(record.channels_for(assignment=None, tracks=tracks), [1, 2])
        self.assertEqual(record.channels_for(assignment='-,3', tracks=tracks), [None, 3])
        with self.assertRaises(ValueError):
            record.channels_for(assignment='1', tracks=tracks)
        with self.assertRaises(ValueError):
            record.channels_for(assignment='1,17', tracks=tracks)

    def test_a_take_sends_each_track_to_its_channel_and_keeps_the_rest(self):
        data = record.assigned(data=copy.deepcopy(TWO_TRACK_SET), channels=[None, LEAD_CHANNEL], port=PORT)
        played = [track.get(record.INSTRUMENT) for track in record.first_song(data)[record.TRACKS]]
        self.assertEqual(played, [BASS_SOUND, LEAD_RECORDED])
        self.assertTrue(data['real_time'])

    def test_a_take_where_nothing_plays_is_refused(self):
        data = {'songs': [{'name': 'song', 'tracks': [{'name': 'lead'}]}]}
        with self.assertRaises(ValueError):
            record.assigned(data=data, channels=[None], port=PORT)


if __name__ == '__main__':
    unittest.main()
