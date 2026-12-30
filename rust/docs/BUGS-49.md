# For 0.42.0 (review-17, tree bf39096c), 30 Dec 2026 (Sam)

**No bug holds it.**

### 1. In the first three starts, the tip also comes first after each sleep (very low)
Emma left it on purpose, and it ends with the third start.

## From the earlier versions of this list
| | Now |
| --- | --- |
| Review-14 couldn't be built for Android: two native functions called `look` | Fixed. **I had missed it**, the original project found it |
| Terminal had no background: `roll` was there twice in its drawing code | Fixed. **I had missed it in review-14.** It was never public |
| "Start again" on Home is hard to see in Nightdrive | Fixed |
| Grey words on light wallpapers | Fixed, 4.7 or better |
| Mirror image gone after the screens change places | Fixed |
| In Symbols, names of folders lie on a star or a disc | Fixed |

## From BUGS-48.md
| | Now |
| --- | --- |
| 1. The drawn map forgets your way | Fixed |
| 2. The tip comes too often | Fixed |
| 3. Unmute jumps to very loud | Fixed |
| 4. "Triforce" is cut | Fixed |
| 5. If Android answers late, one press counts twice | As it was. Only a handheld can show whether it happens |
| 6. Boxes too small on one screen | Fixed |
| 7. No box in Comic on a tall phone | Fixed |
