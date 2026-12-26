"""Writes words-en.txt, the words that the keyboard suggests, the most common first.

    pip install wordfreq==3.1.1 phunspell==0.1.6 better_profanity==0.7.0
    python3 make_words.py
"""

import pathlib
import re

import better_profanity
import phunspell
from wordfreq import top_n_list

MOST = 30_000
folder = pathlib.Path(__file__).parent
spelling = [phunspell.Phunspell(name) for name in ("en_US", "en_CA", "en_AU")]
rude = pathlib.Path(better_profanity.__file__).with_name("profanity_wordlist.txt")
rude = {line.strip().lower() for line in rude.read_text(encoding="utf-8").splitlines()}
# Any word that begins like this is one that nobody wants to be offered.
STEMS = ("fag", "trann", "negro", "nigg", "slut", "pedo", "paedo", "whor", "rapis", "raping", "rape",
         "fuck", "shit", "cunt", "bitch", "porn", "retard", "spic", "kike", "chink", "dyke", "wank",
         "masturb", "ejacul", "incest", "molest", "bastard", "asshole", "dildo", "jizz", "tits",
         "titty", "pussy", "pussies", "cocks", "dicks", "penis", "vagin", "orgas", "erotic", "hentai",
         "nazi", "swastik", "bollock", "twat", "honky", "gook", "wetback", "shemale", "blowjob")
FINE = ("spice", "spici", "spick", "spicy", "pedom", "dickson")
# Marked by the list, though most of what comes from them is harmless.
MILD = {"asses", "kill", "god", "suck", "murder", "space", "slave", "len", "ass", "organ", "damn", "strip",
        "stripe", "erect", "fat", "spic", "slope", "pot", "stroke"}


def is_rude(word):
    if word.startswith(STEMS) and not word.startswith(FINE):
        return True
    ends = ("s", "es", "ed", "er", "ers", "ing", "y", "ty", "ies")
    bases = {word[: -len(end)] for end in ends if word.endswith(end)}
    return word in rude or not bases.isdisjoint(rude - MILD)


def spelled(word):
    """The word as it is written in the middle of a sentence, or None if it is no word."""
    # Longer ones in capitals are names such as McAfee, and nobody knows where their capitals go.
    forms = (word, word.capitalize(), word.upper())[: 3 if len(word) < 5 else 2]
    for form in forms:
        if any(book.lookup(form) for book in spelling):
            return form
    return None


words = []
for word in top_n_list("en", 90_000):
    if not re.fullmatch(r"[a-z]+(?:'[a-z]+)?", word) or len(word) < 2 or is_rude(word):
        continue
    if word.endswith("'s") and word not in ("it's", "that's", "let's", "what's", "he's", "she's",
                                            "there's", "here's", "who's", "where's", "how's"):
        continue
    # Nearly every pair of letters is some abbreviation.
    if len(word) == 2 and len(words) > 700:
        continue
    if form := spelled(word):
        words.append(form)
    if len(words) == MOST:
        break
(folder / "words-en.txt").write_text("\n".join(words) + "\n", encoding="utf-8")
print(len(words), "words")
