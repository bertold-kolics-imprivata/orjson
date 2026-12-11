# SPDX-License-Identifier: MPL-2.0

import pytest

import orjson

from .util import SUPPORTS_MEMORYVIEW, numpy


@pytest.mark.skipif(SUPPORTS_MEMORYVIEW is False, reason="memoryview")
def test_loads_released_memoryview():
    """
    loads() of a released memoryview raises instead of reading freed memory
    """
    # keep the bytearray alive: the old code reads it after release, so it
    # returns a value here instead of depending on what freed memory holds
    ba = bytearray(b"[1,2,3]")
    view = memoryview(ba)
    view.release()
    with pytest.raises(orjson.JSONDecodeError):
        orjson.loads(view)


@pytest.mark.skipif(SUPPORTS_MEMORYVIEW is False, reason="memoryview")
def test_loads_released_memoryview_message():
    view = memoryview(bytearray(b"[1,2,3]"))
    view.release()
    with pytest.raises(orjson.JSONDecodeError, match="memoryview is released"):
        orjson.loads(view)


@pytest.mark.skipif(SUPPORTS_MEMORYVIEW is False, reason="memoryview")
def test_loads_buffer_export_released():
    """
    loads() does not keep an export on a bytearray or memoryview after it returns
    """
    ba = bytearray(b"[1,2,3]")
    view = memoryview(ba)
    assert orjson.loads(ba) == [1, 2, 3]
    assert orjson.loads(view) == [1, 2, 3]
    view.release()
    ba.extend(b" ")  # raises BufferError if an export is still held
    assert orjson.loads(ba) == [1, 2, 3]


def test_loads_key_hash_collision():
    """
    loads() does not return a cached key for a different key with the same hash
    """
    # these have the same xxh3_64 hash (seed 0): the 4 to 8 byte case of xxh3 is
    # a bijection per length, so an 8 byte hash was inverted for 7 bytes
    a, b = "M0ToBixq", "8wv6vDl"
    for first, second in ((a, b), (b, a)):
        assert orjson.loads(f'{{"{first}":1}}') == {first: 1}
        assert orjson.loads(f'{{"{second}":2}}') == {second: 2}


# The initial output buffer is about 4 KiB. These shapes fill it to just short of
# full without growing it, so the closing brackets or later numbers are what
# would run past the end. In a debug build, the old code aborts on them.
BUFFER_LENGTH = 4096 - 40


def test_dumps_nested_arrays_closing():
    """
    dumps() reserves space for the closing brackets of deeply nested arrays
    """
    nested = [None]
    for _ in range(250):
        nested = [nested]
    for target in range(3000, 4000):
        obj = []
        length = 1
        while len(obj) < 26 and length < target:
            n = min((BUFFER_LENGTH - length - 40) // 8, target - length - 3)
            if n < 0:
                break
            obj.append("a" * n)
            length += n + 3
        obj.append(nested)
        assert orjson.loads(orjson.dumps(obj)) == obj


def test_dumps_nested_maps_closing():
    """
    dumps() reserves space for the closing braces of deeply nested maps
    """
    for key_length in range(60):
        nested = {"\x00" * key_length: 1}
        for _ in range(250):
            nested = {"": nested}
        for target in range(1500, 3800):
            obj = []
            length = 1
            while len(obj) < 26 and length < target:
                n = min((BUFFER_LENGTH - length - 40) // 8, target - length - 3)
                if n < 0:
                    break
                obj.append("a" * n)
                length += n + 3
            obj.append(nested)
            assert orjson.loads(orjson.dumps(obj)) == obj


@pytest.mark.parametrize("seq", (list, tuple))
@pytest.mark.parametrize("num_strs", range(2, 6))
def test_dumps_strings_then_numbers(seq, num_strs):
    """
    dumps() does not let strings consume the space reserved for later numbers
    """
    for num_floats in range(1, 27 - num_strs):
        obj = []
        length = 1
        for _ in range(num_strs):
            n = (BUFFER_LENGTH - length - 33) // 8
            obj.append("\x00" * n)
            length += 6 * n + 3
        obj += [-1.7976931348623157e308] * num_floats
        assert orjson.loads(orjson.dumps(seq(obj))) == obj


@pytest.mark.skipif(numpy is None, reason="numpy is not installed")
def test_dumps_numpy_float64_array():
    """
    dumps() reserves enough for float64 arrays of 24-character values
    """
    # the old 24-byte-per-item reserve fits the initial buffer up to about 166
    # items, while 166 of these floats write about 4151 bytes
    for n in range(100, 200):
        obj = [-2.2250738585072014e-308] * n
        arr = numpy.array(obj, numpy.float64)
        assert orjson.loads(orjson.dumps(arr, option=orjson.OPT_SERIALIZE_NUMPY)) == obj
