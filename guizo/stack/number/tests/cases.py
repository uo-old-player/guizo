# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
#
# Written by the Guizo project for the library that comes from openrattleorg/rattle, stack/number, commit
# 4f36dbef49b2921158e45ac58736b33c6f5cbd3e.

"""Writes cases for the tests of `number`, with the answers of the `decimal` of Python.

Usage: python3 cases.py [CASES] [SEED] > cases.txt

The file beside this one is what it writes without arguments. A longer run: write a file, and name it in NUMBER_CASES.
"""

import decimal
import random
import sys

LIMB = 10**9
RULES = {"zero": decimal.ROUND_DOWN, "away": decimal.ROUND_HALF_UP, "even": decimal.ROUND_HALF_EVEN}
decimal.setcontext(decimal.Context(prec=2000, Emax=9999, Emin=-9999, traps=[decimal.InvalidOperation]))
D = decimal.Decimal


def digits(rng: random.Random, most: int) -> str:
    """A run of digits. Long runs of 0 and of 9 are common, since carries and borrows go wrong there."""
    size = rng.choice((1, 2, 8, 9, 10, 17, 18, 19, 27, 28, rng.randint(1, most)))
    if rng.random() < 0.6:
        return "".join(rng.choice("0123456789") for _ in range(size))
    text = ""
    while len(text) < size:
        text += rng.choice(("0", "9", "0", "9", str(rng.randint(0, 9)))) * rng.randint(1, 12)
    return text[:size]


def number(rng: random.Random, places: int = 30) -> str:
    text = rng.choice(("", "", "-", "+")) + digits(rng, 80)
    return f"{text}.{digits(rng, places)[:places]}" if rng.random() < 0.7 else text


def plain(value: D) -> str:
    """The text of `number`: no exponent, and no sign on a zero."""
    return format(abs(value) if value.is_zero() else value, "f")


def place(scale: int) -> D:
    return D((0, (1,), -scale))


def quotient(a: str, b: str, scale: int, rule: str) -> D:
    """Rounded once, from the whole fraction: `decimal` alone would round to its precision first."""
    over, under = D(a).as_integer_ratio(), D(b).as_integer_ratio()
    top, bottom = over[0] * under[1] * 10**scale, over[1] * under[0]
    if bottom < 0:
        top, bottom = -top, -bottom
    whole, rest = divmod(abs(top), bottom)
    if rest and (rule == "away" and 2 * rest >= bottom or rule == "even" and (2 * rest, whole % 2) > (bottom, 0)):
        whole += 1
    return D(-whole if top < 0 else whole).scaleb(-scale)


def blocks(value: int) -> list[int]:
    found = []
    while value:
        value, low = divmod(value, LIMB)
        found.append(low)
    return found


def gives_back(top: int, bottom: int) -> bool:
    """Whether the division by blocks of nine digits guesses one too many, which is rare, and has to correct it."""
    scale = LIMB // (blocks(bottom)[-1] + 1)
    by = blocks(bottom * scale)
    size, rest = len(by), top * scale
    for at in range(len(blocks(top)) - size, -1, -1):
        part = rest // LIMB**at
        high, low = divmod(part // LIMB ** (size - 2), LIMB)
        guess, left = divmod(high, by[-1])
        while guess >= LIMB or guess * by[-2] > left * LIMB + low:
            guess, left = guess - 1, left + by[-1]
            if left >= LIMB:
                break
        if guess * bottom * scale > part:
            return True
        rest -= guess * bottom * scale * LIMB**at
    return False


def division(rng: random.Random, a: str, b: str) -> tuple[str, str]:
    """Two integers. Half of them have blocks at the edges of what a block holds, where a guess goes wrong."""
    if rng.random() < 0.5:
        return a.split(".")[0], b.split(".")[0]
    edge = (0, 1, LIMB // 2, LIMB // 2 - 1, LIMB - 1, LIMB - 2)
    top, bottom = LIMB**3, LIMB + 1
    for _ in range(300):
        top, bottom = (sum(rng.choice(edge) * LIMB**i for i in range(rng.randint(*size))) for size in ((4, 6), (3, 4)))
        if bottom >= LIMB and top >= bottom and gives_back(top, bottom):
            break
    return str(top), rng.choice(("", "-")) + str(bottom)


def main() -> None:
    wanted = int(sys.argv[1]) if len(sys.argv) > 1 else 4400
    seed = int(sys.argv[2]) if len(sys.argv) > 2 else 20261231
    rng = random.Random(seed)
    corrected = 0
    lines = [f"# Written by cases.py with the seed {seed}. OPERATION A B ANSWER..."]
    while len(lines) <= wanted:
        a, b = number(rng), number(rng)
        kind = ("add", "sub", "mul", "cmp", "div", "div", "round", "round", "divrem", "divrem", "parse")[len(lines) % 11]
        rule = rng.choice(tuple(RULES))
        if kind in ("add", "sub", "mul"):
            answer = {"add": D(a) + D(b), "sub": D(a) - D(b), "mul": D(a) * D(b)}[kind]
            lines.append(f"{kind} {a} {b} {plain(answer)}")
        elif kind == "cmp":
            if rng.random() < 0.3:
                b = a + ("0" if "." in a else ".0")
            answer = "Less" if D(a) < D(b) else "Greater" if D(a) > D(b) else "Equal"
            lines.append(f"cmp {a} {b} {answer}")
        elif kind == "div" and not D(b).is_zero():
            scale = rng.choice((0, 1, 2, 9, 40, rng.randint(0, 60)))
            if rng.random() < 0.3:  # A tie: the answer is a half at the last place.
                a = plain(D(b) * (D(rng.randint(-99999, 99999)) * place(scale) + D(5) * place(scale + 1)))
            lines.append(f"div {a} {b} {plain(quotient(a, b, scale, rule))} {scale} {rule}")
        elif kind == "round":
            places = rng.randint(0, 35)
            if rng.random() < 0.4:
                a = a.split(".")[0] + "." + digits(rng, 12)[:12] + "5" + "0" * rng.randint(0, 3)
                places = len(a.split(".")[1].rstrip("0")) - 1
            lines.append(f"round {a} {places} {plain(D(a).quantize(place(places), RULES[rule]))} {rule}")
        elif kind == "divrem":
            a, b = division(rng, a, b)
            if int(b) == 0:
                continue
            corrected += abs(int(b)) >= LIMB and abs(int(a)) >= abs(int(b)) and gives_back(abs(int(a)), abs(int(b)))
            lines.append(f"divrem {a} {b} {plain(D(a) // D(b))},{plain(D(a) % D(b))}")
        elif kind == "parse":
            text = list(a)
            if rng.random() < 0.6:
                text.insert(rng.randint(0, len(text)), rng.choice("+-..eE_,xN"))
            text = "".join(text)
            unsigned = text[1:] if text[0] in "+-" else text
            parts = unsigned.split(".")
            good = len(parts) <= 2 and all(it and it.isdigit() for it in parts)
            lines.append(f"parse {text} - {plain(D(text)) if good else 'refused'}")
    print("\n".join(lines))
    print(f"{wanted} cases, {corrected} of them with a guess that has to be corrected", file=sys.stderr)


if __name__ == "__main__":
    main()
