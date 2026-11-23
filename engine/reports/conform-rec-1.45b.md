# Replay test report conform-rec-1.45b

## Summary

We replayed 500 games recorded from the sim through the Rust engine. At every decision the engine had to offer the same options and reach the same table as the recording.

- 14 played all the way through with every difference explained by an entry in `differences.md`.
- 3 stopped where the sim's player left the rules, which an entry says is expected.
- 483 of them stopped at a difference nothing explains: so one of the engine, the card data or a missing entry is wrong.
- 12580 of the 13069 decisions reached matched in full. 0 engine moves were found by searching and could not be compared with anything the sim recorded.
- Known differences were used 3987 times (the last section counts them by entry).

## Games

| Game | Decisions reached | Matched | Excused | Not compared | Result |
|---|---|---|---|---|---|
| 0 | 6 of 225 | 5 | 1 | 0 | failed: Options at decision 5 |
| 1 | 140 of 303 | 139 | 1 | 0 | failed: Options at decision 139 |
| 2 | 5 of 124 | 4 | 1 | 0 | failed: Options at decision 4 |
| 3 | 6 of 246 | 5 | 1 | 0 | failed: Options at decision 5 |
| 4 | 6 of 260 | 5 | 1 | 0 | failed: Options at decision 5 |
| 5 | 6 of 282 | 5 | 1 | 0 | failed: Options at decision 5 |
| 6 | 5 of 324 | 4 | 1 | 0 | failed: Options at decision 4 |
| 7 | 5 of 192 | 4 | 1 | 0 | failed: Options at decision 4 |
| 8 | 6 of 322 | 5 | 1 | 0 | failed: Options at decision 5 |
| 9 | 5 of 252 | 4 | 1 | 0 | failed: Options at decision 4 |
| 10 | 8 of 285 | 7 | 1 | 0 | failed: Options at decision 7 |
| 11 | 6 of 297 | 5 | 1 | 0 | failed: Options at decision 5 |
| 12 | 32 of 189 | 31 | 1 | 0 | failed: Options at decision 31 |
| 13 | 14 of 250 | 13 | 1 | 0 | failed: Options at decision 13 |
| 14 | 20 of 208 | 19 | 1 | 0 | failed: Options at decision 19 |
| 15 | 13 of 191 | 12 | 1 | 0 | failed: Options at decision 12 |
| 16 | 10 of 300 | 9 | 1 | 0 | failed: Options at decision 9 |
| 17 | 43 of 79 | 42 | 1 | 0 | failed: Options at decision 42 |
| 18 | 188 of 188 | 188 | 127 | 0 | ok |
| 19 | 13 of 298 | 12 | 1 | 0 | failed: Options at decision 12 |
| 20 | 16 of 156 | 15 | 1 | 0 | failed: Options at decision 15 |
| 21 | 5 of 152 | 4 | 1 | 0 | failed: Options at decision 4 |
| 22 | 15 of 246 | 14 | 1 | 0 | failed: Options at decision 14 |
| 23 | 139 of 139 | 139 | 97 | 0 | ok |
| 24 | 132 of 132 | 132 | 45 | 0 | ok |
| 25 | 21 of 106 | 20 | 1 | 0 | failed: Options at decision 20 |
| 26 | 8 of 218 | 7 | 1 | 0 | failed: Options at decision 7 |
| 27 | 24 of 230 | 23 | 12 | 0 | failed: Options at decision 23 |
| 28 | 53 of 131 | 52 | 43 | 0 | failed: Options at decision 52 |
| 29 | 16 of 150 | 15 | 1 | 0 | failed: Options at decision 15 |
| 30 | 5 of 123 | 4 | 1 | 0 | failed: Options at decision 4 |
| 31 | 46 of 231 | 45 | 29 | 0 | failed: Options at decision 45 |
| 32 | 47 of 228 | 46 | 1 | 0 | failed: Options at decision 46 |
| 33 | 5 of 133 | 4 | 1 | 0 | failed: Options at decision 4 |
| 34 | 5 of 265 | 4 | 1 | 0 | failed: Options at decision 4 |
| 35 | 5 of 213 | 4 | 1 | 0 | failed: Options at decision 4 |
| 36 | 79 of 138 | 78 | 56 | 0 | failed: Options at decision 78 |
| 37 | 19 of 239 | 18 | 1 | 0 | failed: Options at decision 18 |
| 38 | 10 of 259 | 9 | 1 | 0 | failed: Options at decision 9 |
| 39 | 9 of 203 | 8 | 1 | 0 | failed: Options at decision 8 |
| 40 | 7 of 260 | 6 | 1 | 0 | failed: Options at decision 6 |
| 41 | 19 of 223 | 18 | 1 | 0 | failed: Options at decision 18 |
| 42 | 6 of 225 | 5 | 1 | 0 | failed: Options at decision 5 |
| 43 | 7 of 209 | 6 | 1 | 0 | failed: Options at decision 6 |
| 44 | 14 of 161 | 13 | 1 | 0 | failed: Options at decision 13 |
| 45 | 117 of 332 | 116 | 103 | 0 | failed: Options at decision 116 |
| 46 | 5 of 264 | 4 | 1 | 0 | failed: Options at decision 4 |
| 47 | 37 of 138 | 36 | 1 | 0 | failed: Options at decision 36 |
| 48 | 5 of 227 | 4 | 1 | 0 | failed: Options at decision 4 |
| 49 | 12 of 263 | 11 | 1 | 0 | failed: Options at decision 11 |
| 50 | 7 of 196 | 6 | 1 | 0 | failed: Options at decision 6 |
| 51 | 22 of 142 | 21 | 1 | 0 | failed: Options at decision 21 |
| 52 | 53 of 235 | 52 | 21 | 0 | failed: Options at decision 52 |
| 53 | 5 of 258 | 4 | 1 | 0 | failed: Options at decision 4 |
| 54 | 6 of 350 | 5 | 1 | 0 | failed: Options at decision 5 |
| 55 | 6 of 211 | 5 | 1 | 0 | failed: Options at decision 5 |
| 56 | 19 of 161 | 18 | 1 | 0 | failed: Options at decision 18 |
| 57 | 5 of 220 | 4 | 1 | 0 | failed: Options at decision 4 |
| 58 | 5 of 170 | 4 | 1 | 0 | failed: Options at decision 4 |
| 59 | 82 of 173 | 81 | 25 | 0 | failed: Options at decision 81 |
| 60 | 9 of 232 | 8 | 1 | 0 | failed: Options at decision 8 |
| 61 | 114 of 114 | 114 | 81 | 0 | ok |
| 62 | 5 of 311 | 4 | 1 | 0 | failed: Options at decision 4 |
| 63 | 6 of 280 | 5 | 1 | 0 | failed: Options at decision 5 |
| 64 | 5 of 318 | 4 | 1 | 0 | failed: Options at decision 4 |
| 65 | 5 of 292 | 4 | 1 | 0 | failed: Options at decision 4 |
| 66 | 7 of 184 | 6 | 1 | 0 | failed: Options at decision 6 |
| 67 | 15 of 255 | 14 | 1 | 0 | failed: Options at decision 14 |
| 68 | 121 of 161 | 120 | 73 | 0 | failed: Options at decision 120 |
| 69 | 9 of 177 | 8 | 1 | 0 | failed: Options at decision 8 |
| 70 | 5 of 175 | 4 | 1 | 0 | failed: Options at decision 4 |
| 71 | 6 of 225 | 5 | 1 | 0 | failed: Options at decision 5 |
| 72 | 60 of 236 | 59 | 1 | 0 | failed: Options at decision 59 |
| 73 | 14 of 210 | 13 | 1 | 0 | failed: Options at decision 13 |
| 74 | 5 of 166 | 4 | 1 | 0 | failed: Options at decision 4 |
| 75 | 47 of 243 | 46 | 10 | 0 | failed: Options at decision 46 |
| 76 | 8 of 213 | 7 | 1 | 0 | failed: Options at decision 7 |
| 77 | 5 of 170 | 4 | 1 | 0 | failed: Options at decision 4 |
| 78 | 24 of 282 | 23 | 1 | 0 | failed: Options at decision 23 |
| 79 | 5 of 217 | 4 | 1 | 0 | failed: Options at decision 4 |
| 80 | 9 of 145 | 8 | 1 | 0 | failed: Options at decision 8 |
| 81 | 5 of 138 | 4 | 1 | 0 | failed: Options at decision 4 |
| 82 | 5 of 151 | 4 | 1 | 0 | failed: Options at decision 4 |
| 83 | 8 of 245 | 7 | 1 | 0 | failed: Options at decision 7 |
| 84 | 110 of 237 | 109 | 56 | 0 | failed: Options at decision 109 |
| 85 | 5 of 335 | 4 | 1 | 0 | failed: Options at decision 4 |
| 86 | 13 of 189 | 12 | 1 | 0 | failed: Options at decision 12 |
| 87 | 6 of 234 | 5 | 1 | 0 | failed: Options at decision 5 |
| 88 | 6 of 316 | 5 | 1 | 0 | failed: Options at decision 5 |
| 89 | 202 of 215 | 201 | 140 | 0 | failed: Options at decision 201 |
| 90 | 5 of 162 | 4 | 1 | 0 | failed: Options at decision 4 |
| 91 | 161 of 177 | 157 | 92 | 0 | left the rules at decision 160 (D020) |
| 92 | 7 of 267 | 6 | 1 | 0 | failed: Options at decision 6 |
| 93 | 5 of 197 | 4 | 1 | 0 | failed: Options at decision 4 |
| 94 | 7 of 156 | 6 | 1 | 0 | failed: Options at decision 6 |
| 95 | 90 of 290 | 89 | 1 | 0 | failed: Options at decision 89 |
| 96 | 6 of 148 | 5 | 1 | 0 | failed: Options at decision 5 |
| 97 | 40 of 188 | 39 | 1 | 0 | failed: Options at decision 39 |
| 98 | 144 of 164 | 143 | 46 | 0 | failed: Options at decision 143 |
| 99 | 6 of 163 | 5 | 1 | 0 | failed: Options at decision 5 |
| 100 | 90 of 267 | 89 | 1 | 0 | failed: Options at decision 89 |
| 101 | 26 of 248 | 25 | 1 | 0 | failed: Options at decision 25 |
| 102 | 47 of 204 | 46 | 13 | 0 | failed: Options at decision 46 |
| 103 | 14 of 228 | 13 | 1 | 0 | failed: Options at decision 13 |
| 104 | 64 of 264 | 63 | 1 | 0 | failed: Options at decision 63 |
| 105 | 209 of 209 | 209 | 127 | 0 | ok |
| 106 | 5 of 166 | 4 | 1 | 0 | failed: Options at decision 4 |
| 107 | 6 of 190 | 5 | 1 | 0 | failed: Options at decision 5 |
| 108 | 39 of 241 | 38 | 1 | 0 | failed: Options at decision 38 |
| 109 | 110 of 208 | 109 | 64 | 0 | failed: Options at decision 109 |
| 110 | 15 of 288 | 14 | 1 | 0 | failed: Options at decision 14 |
| 111 | 61 of 287 | 60 | 16 | 0 | failed: Options at decision 60 |
| 112 | 5 of 347 | 4 | 1 | 0 | failed: Options at decision 4 |
| 113 | 5 of 159 | 4 | 1 | 0 | failed: Options at decision 4 |
| 114 | 117 of 315 | 116 | 41 | 0 | failed: Options at decision 116 |
| 115 | 6 of 199 | 5 | 1 | 0 | failed: Options at decision 5 |
| 116 | 117 of 149 | 116 | 7 | 0 | left the rules at decision 116 (D020) |
| 117 | 141 of 259 | 140 | 128 | 0 | failed: Options at decision 140 |
| 118 | 6 of 201 | 5 | 1 | 0 | failed: Options at decision 5 |
| 119 | 9 of 167 | 8 | 1 | 0 | failed: Options at decision 8 |
| 120 | 20 of 310 | 19 | 1 | 0 | failed: Options at decision 19 |
| 121 | 9 of 369 | 8 | 1 | 0 | failed: Options at decision 8 |
| 122 | 5 of 216 | 4 | 1 | 0 | failed: Options at decision 4 |
| 123 | 76 of 241 | 75 | 6 | 0 | failed: Options at decision 75 |
| 124 | 99 of 99 | 99 | 42 | 0 | ok |
| 125 | 8 of 223 | 7 | 1 | 0 | failed: Options at decision 7 |
| 126 | 5 of 160 | 4 | 1 | 0 | failed: Options at decision 4 |
| 127 | 48 of 126 | 47 | 1 | 0 | failed: Options at decision 47 |
| 128 | 34 of 201 | 33 | 1 | 0 | failed: Options at decision 33 |
| 129 | 5 of 176 | 4 | 1 | 0 | failed: Options at decision 4 |
| 130 | 5 of 218 | 4 | 1 | 0 | failed: Options at decision 4 |
| 131 | 9 of 171 | 8 | 1 | 0 | failed: Options at decision 8 |
| 132 | 19 of 271 | 18 | 1 | 0 | failed: Options at decision 18 |
| 133 | 5 of 163 | 4 | 1 | 0 | failed: Options at decision 4 |
| 134 | 45 of 187 | 44 | 1 | 0 | failed: Options at decision 44 |
| 135 | 49 of 255 | 48 | 1 | 0 | failed: Options at decision 48 |
| 136 | 15 of 197 | 14 | 6 | 0 | failed: Options at decision 14 |
| 137 | 21 of 348 | 20 | 1 | 0 | failed: Options at decision 20 |
| 138 | 12 of 116 | 11 | 1 | 0 | failed: Options at decision 11 |
| 139 | 13 of 230 | 12 | 1 | 0 | failed: Options at decision 12 |
| 140 | 8 of 362 | 7 | 1 | 0 | failed: Options at decision 7 |
| 141 | 8 of 231 | 7 | 1 | 0 | failed: Options at decision 7 |
| 142 | 15 of 209 | 14 | 1 | 0 | failed: Options at decision 14 |
| 143 | 12 of 242 | 11 | 1 | 0 | failed: Options at decision 11 |
| 144 | 24 of 302 | 23 | 1 | 0 | failed: Options at decision 23 |
| 145 | 5 of 148 | 4 | 1 | 0 | failed: Options at decision 4 |
| 146 | 9 of 159 | 8 | 1 | 0 | failed: Options at decision 8 |
| 147 | 77 of 196 | 76 | 6 | 0 | failed: Options at decision 76 |
| 148 | 8 of 208 | 7 | 1 | 0 | failed: Options at decision 7 |
| 149 | 15 of 236 | 14 | 1 | 0 | failed: Options at decision 14 |
| 150 | 17 of 234 | 16 | 1 | 0 | failed: Options at decision 16 |
| 151 | 6 of 281 | 5 | 1 | 0 | failed: Options at decision 5 |
| 152 | 7 of 206 | 6 | 1 | 0 | failed: Options at decision 6 |
| 153 | 11 of 210 | 10 | 1 | 0 | failed: Options at decision 10 |
| 154 | 9 of 290 | 8 | 1 | 0 | failed: Options at decision 8 |
| 155 | 6 of 129 | 5 | 1 | 0 | failed: Options at decision 5 |
| 156 | 6 of 367 | 5 | 1 | 0 | failed: Options at decision 5 |
| 157 | 142 of 182 | 141 | 88 | 0 | failed: Options at decision 141 |
| 158 | 89 of 331 | 88 | 2 | 0 | failed: Options at decision 88 |
| 159 | 5 of 234 | 4 | 1 | 0 | failed: Options at decision 4 |
| 160 | 5 of 258 | 4 | 1 | 0 | failed: Options at decision 4 |
| 161 | 17 of 153 | 16 | 1 | 0 | failed: Options at decision 16 |
| 162 | 7 of 261 | 6 | 1 | 0 | failed: Options at decision 6 |
| 163 | 6 of 215 | 5 | 1 | 0 | failed: Options at decision 5 |
| 164 | 6 of 279 | 5 | 1 | 0 | failed: Options at decision 5 |
| 165 | 5 of 382 | 4 | 1 | 0 | failed: Options at decision 4 |
| 166 | 13 of 139 | 12 | 1 | 0 | failed: Options at decision 12 |
| 167 | 90 of 105 | 89 | 78 | 0 | failed: Options at decision 89 |
| 168 | 21 of 196 | 20 | 9 | 0 | failed: Options at decision 20 |
| 169 | 5 of 222 | 4 | 1 | 0 | failed: Options at decision 4 |
| 170 | 6 of 153 | 5 | 1 | 0 | failed: Options at decision 5 |
| 171 | 32 of 196 | 31 | 1 | 0 | failed: Options at decision 31 |
| 172 | 70 of 260 | 69 | 1 | 0 | failed: Options at decision 69 |
| 173 | 5 of 150 | 4 | 1 | 0 | failed: Options at decision 4 |
| 174 | 39 of 119 | 38 | 1 | 0 | failed: Options at decision 38 |
| 175 | 6 of 228 | 5 | 1 | 0 | failed: Options at decision 5 |
| 176 | 58 of 58 | 58 | 1 | 0 | ok |
| 177 | 108 of 179 | 107 | 86 | 0 | failed: Options at decision 107 |
| 178 | 5 of 262 | 4 | 1 | 0 | failed: Options at decision 4 |
| 179 | 9 of 179 | 8 | 1 | 0 | failed: Options at decision 8 |
| 180 | 9 of 178 | 8 | 1 | 0 | failed: Options at decision 8 |
| 181 | 52 of 165 | 51 | 1 | 0 | failed: Options at decision 51 |
| 182 | 40 of 224 | 39 | 1 | 0 | failed: Options at decision 39 |
| 183 | 9 of 224 | 8 | 1 | 0 | failed: Options at decision 8 |
| 184 | 6 of 262 | 5 | 1 | 0 | failed: Options at decision 5 |
| 185 | 87 of 327 | 86 | 60 | 0 | failed: Options at decision 86 |
| 186 | 9 of 306 | 8 | 1 | 0 | failed: Options at decision 8 |
| 187 | 22 of 162 | 21 | 4 | 0 | failed: Options at decision 21 |
| 188 | 45 of 237 | 44 | 1 | 0 | failed: Options at decision 44 |
| 189 | 5 of 167 | 4 | 1 | 0 | failed: Options at decision 4 |
| 190 | 67 of 220 | 66 | 1 | 0 | failed: Options at decision 66 |
| 191 | 120 of 120 | 120 | 2 | 0 | ok |
| 192 | 28 of 204 | 27 | 1 | 0 | failed: Options at decision 27 |
| 193 | 39 of 170 | 38 | 4 | 0 | failed: Options at decision 38 |
| 194 | 55 of 55 | 55 | 1 | 0 | ok |
| 195 | 112 of 193 | 111 | 90 | 0 | failed: Options at decision 111 |
| 196 | 9 of 228 | 8 | 1 | 0 | failed: Options at decision 8 |
| 197 | 5 of 308 | 4 | 1 | 0 | failed: Options at decision 4 |
| 198 | 66 of 267 | 65 | 1 | 0 | failed: Options at decision 65 |
| 199 | 60 of 307 | 59 | 1 | 0 | failed: Options at decision 59 |
| 200 | 6 of 129 | 5 | 1 | 0 | failed: Options at decision 5 |
| 201 | 5 of 259 | 4 | 1 | 0 | failed: Options at decision 4 |
| 202 | 17 of 214 | 16 | 1 | 0 | failed: Options at decision 16 |
| 203 | 6 of 151 | 5 | 1 | 0 | failed: Options at decision 5 |
| 204 | 7 of 228 | 6 | 1 | 0 | failed: Options at decision 6 |
| 205 | 104 of 180 | 103 | 61 | 0 | failed: Options at decision 103 |
| 206 | 15 of 164 | 14 | 1 | 0 | failed: Options at decision 14 |
| 207 | 25 of 139 | 24 | 1 | 0 | failed: Options at decision 24 |
| 208 | 91 of 108 | 90 | 18 | 0 | failed: Options at decision 90 |
| 209 | 5 of 180 | 4 | 1 | 0 | failed: Options at decision 4 |
| 210 | 19 of 253 | 18 | 1 | 0 | failed: Options at decision 18 |
| 211 | 111 of 294 | 110 | 91 | 0 | failed: Options at decision 110 |
| 212 | 47 of 231 | 46 | 19 | 0 | failed: Options at decision 46 |
| 213 | 5 of 223 | 4 | 1 | 0 | failed: Options at decision 4 |
| 214 | 9 of 225 | 8 | 1 | 0 | failed: Options at decision 8 |
| 215 | 5 of 271 | 4 | 1 | 0 | failed: Options at decision 4 |
| 216 | 8 of 167 | 7 | 1 | 0 | failed: Options at decision 7 |
| 217 | 21 of 159 | 20 | 8 | 0 | failed: Options at decision 20 |
| 218 | 20 of 242 | 19 | 1 | 0 | failed: Options at decision 19 |
| 219 | 144 of 255 | 143 | 81 | 0 | left the rules at decision 143 (D020) |
| 220 | 43 of 156 | 42 | 1 | 0 | failed: Options at decision 42 |
| 221 | 104 of 244 | 103 | 56 | 0 | failed: Options at decision 103 |
| 222 | 33 of 273 | 32 | 22 | 0 | failed: Options at decision 32 |
| 223 | 109 of 273 | 108 | 78 | 0 | failed: Options at decision 108 |
| 224 | 66 of 245 | 65 | 1 | 0 | failed: Options at decision 65 |
| 225 | 5 of 241 | 4 | 1 | 0 | failed: Options at decision 4 |
| 226 | 5 of 316 | 4 | 1 | 0 | failed: Options at decision 4 |
| 227 | 6 of 308 | 5 | 1 | 0 | failed: Options at decision 5 |
| 228 | 9 of 210 | 8 | 1 | 0 | failed: Options at decision 8 |
| 229 | 8 of 177 | 7 | 1 | 0 | failed: Options at decision 7 |
| 230 | 5 of 204 | 4 | 1 | 0 | failed: Options at decision 4 |
| 231 | 96 of 153 | 95 | 50 | 0 | failed: Options at decision 95 |
| 232 | 59 of 225 | 58 | 22 | 0 | failed: Options at decision 58 |
| 233 | 26 of 226 | 25 | 1 | 0 | failed: Options at decision 25 |
| 234 | 26 of 147 | 25 | 1 | 0 | failed: Options at decision 25 |
| 235 | 17 of 343 | 16 | 1 | 0 | failed: Options at decision 16 |
| 236 | 15 of 183 | 14 | 1 | 0 | failed: Options at decision 14 |
| 237 | 5 of 180 | 4 | 1 | 0 | failed: Options at decision 4 |
| 238 | 5 of 318 | 4 | 1 | 0 | failed: Options at decision 4 |
| 239 | 9 of 63 | 8 | 1 | 0 | failed: Options at decision 8 |
| 240 | 29 of 209 | 28 | 1 | 0 | failed: Options at decision 28 |
| 241 | 41 of 192 | 40 | 1 | 0 | failed: Options at decision 40 |
| 242 | 5 of 153 | 4 | 1 | 0 | failed: Options at decision 4 |
| 243 | 36 of 227 | 35 | 24 | 0 | failed: Options at decision 35 |
| 244 | 8 of 181 | 7 | 1 | 0 | failed: Options at decision 7 |
| 245 | 65 of 315 | 64 | 44 | 0 | failed: Options at decision 64 |
| 246 | 5 of 96 | 4 | 1 | 0 | failed: Options at decision 4 |
| 247 | 6 of 262 | 5 | 1 | 0 | failed: Options at decision 5 |
| 248 | 57 of 105 | 56 | 37 | 0 | failed: Options at decision 56 |
| 249 | 5 of 254 | 4 | 1 | 0 | failed: Options at decision 4 |
| 250 | 5 of 212 | 4 | 1 | 0 | failed: Options at decision 4 |
| 251 | 6 of 214 | 5 | 1 | 0 | failed: Options at decision 5 |
| 252 | 6 of 160 | 5 | 1 | 0 | failed: Options at decision 5 |
| 253 | 5 of 216 | 4 | 1 | 0 | failed: Options at decision 4 |
| 254 | 5 of 234 | 4 | 1 | 0 | failed: Options at decision 4 |
| 255 | 33 of 178 | 32 | 3 | 0 | failed: Options at decision 32 |
| 256 | 6 of 115 | 5 | 1 | 0 | failed: Options at decision 5 |
| 257 | 7 of 183 | 6 | 1 | 0 | failed: Options at decision 6 |
| 258 | 5 of 275 | 4 | 1 | 0 | failed: Options at decision 4 |
| 259 | 6 of 129 | 5 | 1 | 0 | failed: Options at decision 5 |
| 260 | 5 of 151 | 4 | 1 | 0 | failed: Options at decision 4 |
| 261 | 5 of 160 | 4 | 1 | 0 | failed: Options at decision 4 |
| 262 | 5 of 255 | 4 | 1 | 0 | failed: Options at decision 4 |
| 263 | 6 of 209 | 5 | 1 | 0 | failed: Options at decision 5 |
| 264 | 68 of 152 | 67 | 1 | 0 | failed: Options at decision 67 |
| 265 | 5 of 227 | 4 | 1 | 0 | failed: Options at decision 4 |
| 266 | 5 of 225 | 4 | 1 | 0 | failed: Options at decision 4 |
| 267 | 6 of 271 | 5 | 1 | 0 | failed: Options at decision 5 |
| 268 | 6 of 210 | 5 | 1 | 0 | failed: Options at decision 5 |
| 269 | 5 of 236 | 4 | 1 | 0 | failed: Options at decision 4 |
| 270 | 142 of 262 | 141 | 77 | 0 | failed: Options at decision 141 |
| 271 | 153 of 297 | 152 | 65 | 0 | failed: Options at decision 152 |
| 272 | 5 of 231 | 4 | 1 | 0 | failed: Options at decision 4 |
| 273 | 5 of 184 | 4 | 1 | 0 | failed: Options at decision 4 |
| 274 | 5 of 234 | 4 | 1 | 0 | failed: Options at decision 4 |
| 275 | 6 of 201 | 5 | 1 | 0 | failed: Options at decision 5 |
| 276 | 51 of 253 | 50 | 1 | 0 | failed: Options at decision 50 |
| 277 | 24 of 299 | 23 | 3 | 0 | failed: Options at decision 23 |
| 278 | 5 of 226 | 4 | 1 | 0 | failed: Options at decision 4 |
| 279 | 70 of 224 | 69 | 35 | 0 | failed: Options at decision 69 |
| 280 | 8 of 253 | 7 | 1 | 0 | failed: Options at decision 7 |
| 281 | 6 of 235 | 5 | 1 | 0 | failed: Options at decision 5 |
| 282 | 5 of 247 | 4 | 1 | 0 | failed: Options at decision 4 |
| 283 | 6 of 227 | 5 | 1 | 0 | failed: Options at decision 5 |
| 284 | 6 of 201 | 5 | 1 | 0 | failed: Options at decision 5 |
| 285 | 5 of 253 | 4 | 1 | 0 | failed: Options at decision 4 |
| 286 | 5 of 231 | 4 | 1 | 0 | failed: Options at decision 4 |
| 287 | 7 of 258 | 6 | 1 | 0 | failed: Options at decision 6 |
| 288 | 45 of 140 | 44 | 1 | 0 | failed: Options at decision 44 |
| 289 | 5 of 299 | 4 | 1 | 0 | failed: Options at decision 4 |
| 290 | 5 of 253 | 4 | 1 | 0 | failed: Options at decision 4 |
| 291 | 5 of 222 | 4 | 1 | 0 | failed: Options at decision 4 |
| 292 | 6 of 210 | 5 | 1 | 0 | failed: Options at decision 5 |
| 293 | 163 of 163 | 163 | 136 | 0 | ok |
| 294 | 112 of 259 | 111 | 1 | 0 | failed: Options at decision 111 |
| 295 | 18 of 262 | 17 | 1 | 0 | failed: Options at decision 17 |
| 296 | 58 of 173 | 57 | 5 | 0 | failed: Options at decision 57 |
| 297 | 31 of 188 | 30 | 1 | 0 | failed: Options at decision 30 |
| 298 | 5 of 221 | 4 | 1 | 0 | failed: Options at decision 4 |
| 299 | 6 of 206 | 5 | 1 | 0 | failed: Options at decision 5 |
| 300 | 6 of 225 | 5 | 1 | 0 | failed: Options at decision 5 |
| 301 | 5 of 128 | 4 | 1 | 0 | failed: Options at decision 4 |
| 302 | 5 of 145 | 4 | 1 | 0 | failed: Options at decision 4 |
| 303 | 6 of 243 | 5 | 1 | 0 | failed: Options at decision 5 |
| 304 | 5 of 223 | 4 | 1 | 0 | failed: Options at decision 4 |
| 305 | 5 of 282 | 4 | 1 | 0 | failed: Options at decision 4 |
| 306 | 51 of 189 | 50 | 1 | 0 | failed: Options at decision 50 |
| 307 | 7 of 255 | 6 | 1 | 0 | failed: Options at decision 6 |
| 308 | 13 of 192 | 12 | 3 | 0 | failed: Options at decision 12 |
| 309 | 5 of 228 | 4 | 1 | 0 | failed: Options at decision 4 |
| 310 | 6 of 240 | 5 | 1 | 0 | failed: Options at decision 5 |
| 311 | 6 of 208 | 5 | 1 | 0 | failed: Options at decision 5 |
| 312 | 5 of 167 | 4 | 1 | 0 | failed: Options at decision 4 |
| 313 | 91 of 152 | 90 | 3 | 0 | failed: Options at decision 90 |
| 314 | 5 of 197 | 4 | 1 | 0 | failed: Options at decision 4 |
| 315 | 6 of 221 | 5 | 1 | 0 | failed: Options at decision 5 |
| 316 | 5 of 252 | 4 | 1 | 0 | failed: Options at decision 4 |
| 317 | 135 of 225 | 134 | 90 | 0 | failed: Options at decision 134 |
| 318 | 7 of 218 | 6 | 1 | 0 | failed: Options at decision 6 |
| 319 | 6 of 163 | 5 | 1 | 0 | failed: Options at decision 5 |
| 320 | 8 of 291 | 7 | 1 | 0 | failed: Options at decision 7 |
| 321 | 5 of 219 | 4 | 1 | 0 | failed: Options at decision 4 |
| 322 | 5 of 227 | 4 | 1 | 0 | failed: Options at decision 4 |
| 323 | 12 of 214 | 11 | 1 | 0 | failed: Options at decision 11 |
| 324 | 6 of 159 | 5 | 1 | 0 | failed: Options at decision 5 |
| 325 | 5 of 166 | 4 | 1 | 0 | failed: Options at decision 4 |
| 326 | 5 of 198 | 4 | 1 | 0 | failed: Options at decision 4 |
| 327 | 6 of 129 | 5 | 1 | 0 | failed: Options at decision 5 |
| 328 | 6 of 163 | 5 | 1 | 0 | failed: Options at decision 5 |
| 329 | 5 of 199 | 4 | 1 | 0 | failed: Options at decision 4 |
| 330 | 5 of 149 | 4 | 1 | 0 | failed: Options at decision 4 |
| 331 | 6 of 192 | 5 | 1 | 0 | failed: Options at decision 5 |
| 332 | 5 of 166 | 4 | 1 | 0 | failed: Options at decision 4 |
| 333 | 5 of 195 | 4 | 1 | 0 | failed: Options at decision 4 |
| 334 | 5 of 209 | 4 | 1 | 0 | failed: Options at decision 4 |
| 335 | 43 of 266 | 42 | 1 | 0 | failed: Options at decision 42 |
| 336 | 14 of 167 | 13 | 1 | 0 | failed: Options at decision 13 |
| 337 | 5 of 199 | 4 | 1 | 0 | failed: Options at decision 4 |
| 338 | 5 of 203 | 4 | 1 | 0 | failed: Options at decision 4 |
| 339 | 15 of 193 | 14 | 1 | 0 | failed: Options at decision 14 |
| 340 | 63 of 226 | 62 | 1 | 0 | failed: Options at decision 62 |
| 341 | 8 of 231 | 7 | 1 | 0 | failed: Options at decision 7 |
| 342 | 5 of 175 | 4 | 1 | 0 | failed: Options at decision 4 |
| 343 | 6 of 263 | 5 | 1 | 0 | failed: Options at decision 5 |
| 344 | 226 of 226 | 226 | 191 | 0 | ok |
| 345 | 6 of 188 | 5 | 1 | 0 | failed: Options at decision 5 |
| 346 | 41 of 238 | 40 | 1 | 0 | failed: Options at decision 40 |
| 347 | 6 of 132 | 5 | 1 | 0 | failed: Options at decision 5 |
| 348 | 5 of 198 | 4 | 1 | 0 | failed: Options at decision 4 |
| 349 | 5 of 180 | 4 | 1 | 0 | failed: Options at decision 4 |
| 350 | 5 of 315 | 4 | 1 | 0 | failed: Options at decision 4 |
| 351 | 6 of 151 | 5 | 1 | 0 | failed: Options at decision 5 |
| 352 | 6 of 162 | 5 | 1 | 0 | failed: Options at decision 5 |
| 353 | 5 of 253 | 4 | 1 | 0 | failed: Options at decision 4 |
| 354 | 5 of 252 | 4 | 1 | 0 | failed: Options at decision 4 |
| 355 | 6 of 212 | 5 | 1 | 0 | failed: Options at decision 5 |
| 356 | 5 of 245 | 4 | 1 | 0 | failed: Options at decision 4 |
| 357 | 5 of 216 | 4 | 1 | 0 | failed: Options at decision 4 |
| 358 | 5 of 237 | 4 | 1 | 0 | failed: Options at decision 4 |
| 359 | 6 of 215 | 5 | 1 | 0 | failed: Options at decision 5 |
| 360 | 6 of 255 | 5 | 1 | 0 | failed: Options at decision 5 |
| 361 | 5 of 148 | 4 | 1 | 0 | failed: Options at decision 4 |
| 362 | 5 of 198 | 4 | 1 | 0 | failed: Options at decision 4 |
| 363 | 6 of 210 | 5 | 1 | 0 | failed: Options at decision 5 |
| 364 | 67 of 293 | 66 | 4 | 0 | failed: Options at decision 66 |
| 365 | 5 of 267 | 4 | 1 | 0 | failed: Options at decision 4 |
| 366 | 5 of 290 | 4 | 1 | 0 | failed: Options at decision 4 |
| 367 | 6 of 101 | 5 | 1 | 0 | failed: Options at decision 5 |
| 368 | 32 of 253 | 31 | 13 | 0 | failed: Options at decision 31 |
| 369 | 181 of 181 | 181 | 109 | 0 | ok |
| 370 | 5 of 150 | 4 | 1 | 0 | failed: Options at decision 4 |
| 371 | 6 of 192 | 5 | 1 | 0 | failed: Options at decision 5 |
| 372 | 6 of 127 | 5 | 1 | 0 | failed: Options at decision 5 |
| 373 | 5 of 247 | 4 | 1 | 0 | failed: Options at decision 4 |
| 374 | 5 of 175 | 4 | 1 | 0 | failed: Options at decision 4 |
| 375 | 83 of 195 | 82 | 31 | 0 | failed: Options at decision 82 |
| 376 | 5 of 218 | 4 | 1 | 0 | failed: Options at decision 4 |
| 377 | 5 of 191 | 4 | 1 | 0 | failed: Options at decision 4 |
| 378 | 5 of 194 | 4 | 1 | 0 | failed: Options at decision 4 |
| 379 | 6 of 186 | 5 | 1 | 0 | failed: Options at decision 5 |
| 380 | 6 of 215 | 5 | 1 | 0 | failed: Options at decision 5 |
| 381 | 5 of 140 | 4 | 1 | 0 | failed: Options at decision 4 |
| 382 | 22 of 169 | 21 | 3 | 0 | failed: Options at decision 21 |
| 383 | 6 of 129 | 5 | 1 | 0 | failed: Options at decision 5 |
| 384 | 5 of 175 | 4 | 1 | 0 | failed: Options at decision 4 |
| 385 | 52 of 175 | 51 | 1 | 0 | failed: Options at decision 51 |
| 386 | 24 of 291 | 23 | 3 | 0 | failed: Options at decision 23 |
| 387 | 6 of 258 | 5 | 1 | 0 | failed: Options at decision 5 |
| 388 | 6 of 264 | 5 | 1 | 0 | failed: Options at decision 5 |
| 389 | 9 of 249 | 8 | 1 | 0 | failed: Options at decision 8 |
| 390 | 5 of 194 | 4 | 1 | 0 | failed: Options at decision 4 |
| 391 | 5 of 201 | 4 | 1 | 0 | failed: Options at decision 4 |
| 392 | 5 of 221 | 4 | 1 | 0 | failed: Options at decision 4 |
| 393 | 5 of 183 | 4 | 1 | 0 | failed: Options at decision 4 |
| 394 | 28 of 156 | 27 | 1 | 0 | failed: Options at decision 27 |
| 395 | 5 of 181 | 4 | 1 | 0 | failed: Options at decision 4 |
| 396 | 5 of 236 | 4 | 1 | 0 | failed: Options at decision 4 |
| 397 | 5 of 168 | 4 | 1 | 0 | failed: Options at decision 4 |
| 398 | 48 of 188 | 47 | 3 | 0 | failed: Options at decision 47 |
| 399 | 6 of 199 | 5 | 1 | 0 | failed: Options at decision 5 |
| 400 | 151 of 194 | 150 | 1 | 0 | failed: Options at decision 150 |
| 401 | 7 of 224 | 6 | 1 | 0 | failed: Options at decision 6 |
| 402 | 5 of 210 | 4 | 1 | 0 | failed: Options at decision 4 |
| 403 | 5 of 129 | 4 | 1 | 0 | failed: Options at decision 4 |
| 404 | 53 of 226 | 52 | 1 | 0 | failed: Options at decision 52 |
| 405 | 5 of 183 | 4 | 1 | 0 | failed: Options at decision 4 |
| 406 | 5 of 310 | 4 | 1 | 0 | failed: Options at decision 4 |
| 407 | 6 of 162 | 5 | 1 | 0 | failed: Options at decision 5 |
| 408 | 6 of 163 | 5 | 1 | 0 | failed: Options at decision 5 |
| 409 | 5 of 236 | 4 | 1 | 0 | failed: Options at decision 4 |
| 410 | 5 of 243 | 4 | 1 | 0 | failed: Options at decision 4 |
| 411 | 6 of 178 | 5 | 1 | 0 | failed: Options at decision 5 |
| 412 | 6 of 158 | 5 | 1 | 0 | failed: Options at decision 5 |
| 413 | 222 of 235 | 221 | 87 | 0 | failed: Options at decision 221 |
| 414 | 5 of 229 | 4 | 1 | 0 | failed: Options at decision 4 |
| 415 | 18 of 186 | 17 | 1 | 0 | failed: Options at decision 17 |
| 416 | 5 of 173 | 4 | 1 | 0 | failed: Options at decision 4 |
| 417 | 5 of 208 | 4 | 1 | 0 | failed: Options at decision 4 |
| 418 | 5 of 257 | 4 | 1 | 0 | failed: Options at decision 4 |
| 419 | 6 of 171 | 5 | 1 | 0 | failed: Options at decision 5 |
| 420 | 36 of 153 | 35 | 1 | 0 | failed: Options at decision 35 |
| 421 | 5 of 186 | 4 | 1 | 0 | failed: Options at decision 4 |
| 422 | 45 of 213 | 44 | 5 | 0 | failed: Options at decision 44 |
| 423 | 6 of 268 | 5 | 1 | 0 | failed: Options at decision 5 |
| 424 | 80 of 196 | 79 | 3 | 0 | failed: Options at decision 79 |
| 425 | 5 of 258 | 4 | 1 | 0 | failed: Options at decision 4 |
| 426 | 5 of 198 | 4 | 1 | 0 | failed: Options at decision 4 |
| 427 | 6 of 168 | 5 | 1 | 0 | failed: Options at decision 5 |
| 428 | 6 of 240 | 5 | 1 | 0 | failed: Options at decision 5 |
| 429 | 93 of 235 | 92 | 1 | 0 | failed: Options at decision 92 |
| 430 | 5 of 171 | 4 | 1 | 0 | failed: Options at decision 4 |
| 431 | 76 of 180 | 75 | 2 | 0 | failed: Options at decision 75 |
| 432 | 6 of 206 | 5 | 1 | 0 | failed: Options at decision 5 |
| 433 | 5 of 255 | 4 | 1 | 0 | failed: Options at decision 4 |
| 434 | 5 of 213 | 4 | 1 | 0 | failed: Options at decision 4 |
| 435 | 6 of 181 | 5 | 1 | 0 | failed: Options at decision 5 |
| 436 | 6 of 263 | 5 | 1 | 0 | failed: Options at decision 5 |
| 437 | 5 of 292 | 4 | 1 | 0 | failed: Options at decision 4 |
| 438 | 5 of 193 | 4 | 1 | 0 | failed: Options at decision 4 |
| 439 | 6 of 209 | 5 | 1 | 0 | failed: Options at decision 5 |
| 440 | 50 of 206 | 49 | 1 | 0 | failed: Options at decision 49 |
| 441 | 8 of 201 | 7 | 1 | 0 | failed: Options at decision 7 |
| 442 | 42 of 132 | 41 | 3 | 0 | failed: Options at decision 41 |
| 443 | 6 of 250 | 5 | 1 | 0 | failed: Options at decision 5 |
| 444 | 6 of 149 | 5 | 1 | 0 | failed: Options at decision 5 |
| 445 | 5 of 220 | 4 | 1 | 0 | failed: Options at decision 4 |
| 446 | 5 of 225 | 4 | 1 | 0 | failed: Options at decision 4 |
| 447 | 6 of 159 | 5 | 1 | 0 | failed: Options at decision 5 |
| 448 | 6 of 211 | 5 | 1 | 0 | failed: Options at decision 5 |
| 449 | 107 of 209 | 106 | 21 | 0 | failed: Options at decision 106 |
| 450 | 6 of 126 | 5 | 1 | 0 | failed: Options at decision 5 |
| 451 | 5 of 166 | 4 | 1 | 0 | failed: Options at decision 4 |
| 452 | 5 of 243 | 4 | 1 | 0 | failed: Options at decision 4 |
| 453 | 64 of 185 | 63 | 1 | 0 | failed: Options at decision 63 |
| 454 | 76 of 192 | 75 | 1 | 0 | failed: Options at decision 75 |
| 455 | 6 of 207 | 5 | 1 | 0 | failed: Options at decision 5 |
| 456 | 6 of 155 | 5 | 1 | 0 | failed: Options at decision 5 |
| 457 | 37 of 195 | 36 | 1 | 0 | failed: Options at decision 36 |
| 458 | 5 of 263 | 4 | 1 | 0 | failed: Options at decision 4 |
| 459 | 6 of 222 | 5 | 1 | 0 | failed: Options at decision 5 |
| 460 | 7 of 246 | 6 | 1 | 0 | failed: Options at decision 6 |
| 461 | 5 of 205 | 4 | 1 | 0 | failed: Options at decision 4 |
| 462 | 92 of 184 | 91 | 17 | 0 | failed: Options at decision 91 |
| 463 | 38 of 151 | 37 | 1 | 0 | failed: Options at decision 37 |
| 464 | 116 of 116 | 116 | 48 | 0 | ok |
| 465 | 25 of 142 | 24 | 1 | 0 | failed: Options at decision 24 |
| 466 | 5 of 196 | 4 | 1 | 0 | failed: Options at decision 4 |
| 467 | 6 of 213 | 5 | 1 | 0 | failed: Options at decision 5 |
| 468 | 5 of 174 | 4 | 1 | 0 | failed: Options at decision 4 |
| 469 | 5 of 140 | 4 | 1 | 0 | failed: Options at decision 4 |
| 470 | 5 of 181 | 4 | 1 | 0 | failed: Options at decision 4 |
| 471 | 14 of 131 | 13 | 1 | 0 | failed: Options at decision 13 |
| 472 | 6 of 224 | 5 | 1 | 0 | failed: Options at decision 5 |
| 473 | 6 of 217 | 5 | 1 | 0 | failed: Options at decision 5 |
| 474 | 5 of 257 | 4 | 1 | 0 | failed: Options at decision 4 |
| 475 | 5 of 208 | 4 | 1 | 0 | failed: Options at decision 4 |
| 476 | 6 of 221 | 5 | 1 | 0 | failed: Options at decision 5 |
| 477 | 5 of 141 | 4 | 1 | 0 | failed: Options at decision 4 |
| 478 | 5 of 179 | 4 | 1 | 0 | failed: Options at decision 4 |
| 479 | 5 of 183 | 4 | 1 | 0 | failed: Options at decision 4 |
| 480 | 6 of 162 | 5 | 1 | 0 | failed: Options at decision 5 |
| 481 | 5 of 185 | 4 | 1 | 0 | failed: Options at decision 4 |
| 482 | 5 of 213 | 4 | 1 | 0 | failed: Options at decision 4 |
| 483 | 6 of 151 | 5 | 1 | 0 | failed: Options at decision 5 |
| 484 | 6 of 246 | 5 | 1 | 0 | failed: Options at decision 5 |
| 485 | 5 of 177 | 4 | 1 | 0 | failed: Options at decision 4 |
| 486 | 6 of 244 | 5 | 1 | 0 | failed: Options at decision 5 |
| 487 | 6 of 144 | 5 | 1 | 0 | failed: Options at decision 5 |
| 488 | 6 of 181 | 5 | 1 | 0 | failed: Options at decision 5 |
| 489 | 77 of 182 | 76 | 1 | 0 | failed: Options at decision 76 |
| 490 | 5 of 201 | 4 | 1 | 0 | failed: Options at decision 4 |
| 491 | 6 of 166 | 5 | 1 | 0 | failed: Options at decision 5 |
| 492 | 6 of 208 | 5 | 1 | 0 | failed: Options at decision 5 |
| 493 | 6 of 245 | 5 | 1 | 0 | failed: Options at decision 5 |
| 494 | 5 of 188 | 4 | 1 | 0 | failed: Options at decision 4 |
| 495 | 5 of 278 | 4 | 1 | 0 | failed: Options at decision 4 |
| 496 | 141 of 141 | 141 | 1 | 0 | ok |
| 497 | 22 of 166 | 21 | 1 | 0 | failed: Options at decision 21 |
| 498 | 158 of 171 | 157 | 57 | 0 | failed: Options at decision 157 |
| 499 | 6 of 209 | 5 | 1 | 0 | failed: Options at decision 5 |

## Why games failed

- **41 games** (Options): options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]. Games 19, 20, 22, 60, 78, 80, ....
- **34 games** (Options): options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]. Games 25, 63, 71, 76, 115, 127, ....
- **34 games** (Options): options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]. Games 4, 6, 33, 62, 68, 69, ....
- **34 games** (Options): options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]. Games 3, 30, 70, 73, 96, 117, ....
- **30 games** (Options): options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]. Games 8, 39, 74, 82, 87, 92, ....
- **28 games** (Options): options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]. Games 0, 1, 85, 89, 120, 142, ....
- **28 games** (Options): options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]. Games 9, 29, 34, 36, 37, 38, ....
- **26 games** (Options): options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]. Games 45, 100, 103, 153, 189, 197, ....
- **24 games** (Options): options: only the recording has pick P-084 (deck) [PlayerTurn_Action]. Games 13, 49, 53, 67, 83, 84, ....
- **24 games** (Options): options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]. Games 2, 43, 52, 97, 119, 152, ....
- **24 games** (Options): options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]. Games 27, 32, 65, 86, 128, 129, ....
- **23 games** (Options): options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]. Games 46, 58, 81, 98, 122, 137, ....
- **16 games** (Options): options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]. Games 11, 28, 72, 94, 108, 111, ....
- **15 games** (Options): options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]. Games 14, 21, 56, 88, 131, 165, ....
- **10 games** (Options): options: only the recording has pick OP17-048 (deck) [PlayerTurn_Action]. Games 5, 10, 16, 51, 55, 180, ....
- **10 games** (Options): options: only the recording has pick OP17-056 (deck) [PlayerTurn_Action]. Games 17, 42, 47, 112, 159, 160, ....
- **9 games** (Options): options: only the recording has pick OP17-046 (deck) [PlayerTurn_Action]. Games 15, 31, 75, 107, 174, 276, ....
- **9 games** (Options): options: only the recording has pick OP17-049 (deck) [PlayerTurn_Action]. Games 35, 64, 104, 150, 215, 356, ....
- **8 games** (Options): options: only the recording has pick OP17-054 (deck) [PlayerTurn_Action]. Games 54, 66, 234, 348, 450, 457, ....
- **8 games** (Options): options: only the recording has pick OP17-118 (deck) [PlayerTurn_Action]. Games 12, 102, 155, 272, 291, 310, ....
- **7 games** (Options): options: only the recording has pick OP17-045 (deck) [PlayerTurn_Action]. Games 7, 79, 101, 148, 158, 323, ....
- **7 games** (Options): options: only the recording has pick OP17-052 (deck) [PlayerTurn_Action]. Games 41, 188, 218, 281, 296, 312, ....
- **6 games** (Options): options: only the recording has pick OP17-055 (deck) [PlayerTurn_Action]. Games 44, 147, 170, 368, 391, 396.
- **5 games** (Options): options: only the recording has pick OP08-051 (deck) [PlayerTurn_Action]. Games 26, 206, 208, 332, 403.
- **5 games** (Options): options: only the recording has pick OP17-044 (deck) [PlayerTurn_Action]. Games 161, 198, 216, 260, 294.
- **4 games** (Options): options: only the recording has pick EB05-028 (deck) [PlayerTurn_Action]. Games 118, 297, 451, 495.
- **3 games** (Options): options: only the recording has pick ST25-001 (deck) [Life_ActivateTrigger]. Games 59, 277, 386.
- **2 games** (Options): options: only the recording has pick EB05-021 (deck) [Life_ActivateTrigger]. Games 255, 442.
- **2 games** (Options): options: only the recording has pick OP17-040 (deck) [PlayerTurn_Action]. Games 48, 473.
- **2 games** (Options): options: only the recording has pick OP17-050 (deck) [PlayerTurn_Action]. Games 316, 452.
- **1 game** (Options): options: only the recording has pick OP09-051 (deck) [Life_ActivateTrigger]. Games 308.
- **1 game** (Options): options: only the recording has pick OP09-056 (deck) [Life_ActivateTrigger]. Games 382.
- **1 game** (Options): options: only the recording has pick OP09-057 (deck) [Life_ActivateTrigger]. Games 317.
- **1 game** (Options): options: only the recording has pick OP16-056 (deck) [Life_ActivateTrigger]. Games 398.
- **1 game** (Options): options: only the recording has pick ST25-002 (deck) [Life_ActivateTrigger]. Games 422.

## First difference in each failed game

### Game 0 (recordings-1.45b/0.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -230 `{"card":-230,"kind":"click"}` |  |
| pick card -80 `{"card":-80,"kind":"click"}` |  |
| pick card -490 `{"card":-490,"kind":"click"}` |  |

### Game 1 (recordings-1.45b/1.json.gz)

Decision 139 (sim step 139), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 350 `{"card":350,"kind":"click"}` |  |
| pick card 170 `{"card":170,"kind":"click"}` |  |
| pick card 500 `{"card":500,"kind":"click"}` |  |

### Game 2 (recordings-1.45b/2.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -180 `{"card":-180,"kind":"click"}` |  |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |

### Game 3 (recordings-1.45b/3.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 430 `{"card":430,"kind":"click"}` |  |
| pick card 140 `{"card":140,"kind":"click"}` |  |
| pick card 360 `{"card":360,"kind":"click"}` |  |
| pick card 160 `{"card":160,"kind":"click"}` |  |

### Game 4 (recordings-1.45b/4.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -70 `{"card":-70,"kind":"click"}` |  |
| pick card -250 `{"card":-250,"kind":"click"}` |  |
| pick card -450 `{"card":-450,"kind":"click"}` |  |

### Game 5 (recordings-1.45b/5.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-048 (deck) [PlayerTurn_Action]

the recording offers pick OP17-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -20 `{"card":-20,"kind":"click"}` |  |
| pick card -360 `{"card":-360,"kind":"click"}` |  |

### Game 6 (recordings-1.45b/6.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -270 `{"card":-270,"kind":"click"}` |  |
| pick card -220 `{"card":-220,"kind":"click"}` |  |
| pick card -470 `{"card":-470,"kind":"click"}` |  |

### Game 7 (recordings-1.45b/7.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-045 (deck) [PlayerTurn_Action]

the recording offers pick OP17-045 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -100 `{"card":-100,"kind":"click"}` |  |
| pick card -80 `{"card":-80,"kind":"click"}` |  |

### Game 8 (recordings-1.45b/8.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -60 `{"card":-60,"kind":"click"}` |  |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -450 `{"card":-450,"kind":"click"}` |  |
| pick card -230 `{"card":-230,"kind":"click"}` |  |

### Game 9 (recordings-1.45b/9.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 260 `{"card":260,"kind":"click"}` |  |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 420 `{"card":420,"kind":"click"}` |  |

### Game 10 (recordings-1.45b/10.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick OP17-048 (deck) [PlayerTurn_Action]

the recording offers pick OP17-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 360 `{"card":360,"kind":"click"}` |  |

### Game 11 (recordings-1.45b/11.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 150 `{"card":150,"kind":"click"}` |  |
| pick card 20 `{"card":20,"kind":"click"}` |  |
| pick card 400 `{"card":400,"kind":"click"}` |  |

### Game 12 (recordings-1.45b/12.json.gz)

Decision 31 (sim step 31), Options: options: only the recording has pick OP17-118 (deck) [PlayerTurn_Action]

the recording offers pick OP17-118 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 170 `{"card":170,"kind":"click"}` |  |
| pick card 420 `{"card":420,"kind":"click"}` |  |

### Game 13 (recordings-1.45b/13.json.gz)

Decision 13 (sim step 13), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 150 `{"card":150,"kind":"click"}` |  |
| pick card 280 `{"card":280,"kind":"click"}` |  |
| pick card 300 `{"card":300,"kind":"click"}` |  |

### Game 14 (recordings-1.45b/14.json.gz)

Decision 19 (sim step 19), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -460 `{"card":-460,"kind":"click"}` |  |
| pick card -250 `{"card":-250,"kind":"click"}` |  |

### Game 15 (recordings-1.45b/15.json.gz)

Decision 12 (sim step 12), Options: options: only the recording has pick OP17-046 (deck) [PlayerTurn_Action]

the recording offers pick OP17-046 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -100 `{"card":-100,"kind":"click"}` |  |
| pick card -210 `{"card":-210,"kind":"click"}` |  |

### Game 16 (recordings-1.45b/16.json.gz)

Decision 9 (sim step 9), Options: options: only the recording has pick OP17-048 (deck) [PlayerTurn_Action]

the recording offers pick OP17-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 190 `{"card":190,"kind":"click"}` |  |
| pick card 370 `{"card":370,"kind":"click"}` |  |

### Game 17 (recordings-1.45b/17.json.gz)

Decision 42 (sim step 42), Options: options: only the recording has pick OP17-056 (deck) [PlayerTurn_Action]

the recording offers pick OP17-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -380 `{"card":-380,"kind":"click"}` |  |
| pick card -470 `{"card":-470,"kind":"click"}` |  |

### Game 19 (recordings-1.45b/19.json.gz)

Decision 12 (sim step 12), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 160 `{"card":160,"kind":"click"}` |  |
| pick card 470 `{"card":470,"kind":"click"}` |  |
| pick card 100 `{"card":100,"kind":"click"}` |  |
| pick card 70 `{"card":70,"kind":"click"}` |  |

### Game 20 (recordings-1.45b/20.json.gz)

Decision 15 (sim step 15), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -230 `{"card":-230,"kind":"click"}` |  |
| pick card -300 `{"card":-300,"kind":"click"}` |  |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -70 `{"card":-70,"kind":"click"}` |  |

### Game 21 (recordings-1.45b/21.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 160 `{"card":160,"kind":"click"}` |  |
| pick card 290 `{"card":290,"kind":"click"}` |  |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 250 `{"card":250,"kind":"click"}` |  |

### Game 22 (recordings-1.45b/22.json.gz)

Decision 14 (sim step 14), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -320 `{"card":-320,"kind":"click"}` |  |
| pick card -170 `{"card":-170,"kind":"click"}` |  |
| pick card -80 `{"card":-80,"kind":"click"}` |  |

### Game 25 (recordings-1.45b/25.json.gz)

Decision 20 (sim step 20), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 310 `{"card":310,"kind":"click"}` |  |
| pick card 80 `{"card":80,"kind":"click"}` |  |
| pick card 30 `{"card":30,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |

### Game 26 (recordings-1.45b/26.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick OP08-051 (deck) [PlayerTurn_Action]

the recording offers pick OP08-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 30 `{"card":30,"kind":"click"}` |  |

### Game 27 (recordings-1.45b/27.json.gz)

Decision 23 (sim step 23), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 490 `{"card":490,"kind":"click"}` |  |
| pick card 330 `{"card":330,"kind":"click"}` |  |
| pick card 280 `{"card":280,"kind":"click"}` |  |

### Game 28 (recordings-1.45b/28.json.gz)

Decision 52 (sim step 52), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -390 `{"card":-390,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |
| pick card -370 `{"card":-370,"kind":"click"}` |  |

### Game 29 (recordings-1.45b/29.json.gz)

Decision 15 (sim step 15), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 240 `{"card":240,"kind":"click"}` |  |
| pick card 30 `{"card":30,"kind":"click"}` |  |
| pick card 370 `{"card":370,"kind":"click"}` |  |
| pick card 420 `{"card":420,"kind":"click"}` |  |

### Game 30 (recordings-1.45b/30.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -260 `{"card":-260,"kind":"click"}` |  |
| pick card -10 `{"card":-10,"kind":"click"}` |  |
| pick card -150 `{"card":-150,"kind":"click"}` |  |

### Game 31 (recordings-1.45b/31.json.gz)

Decision 45 (sim step 45), Options: options: only the recording has pick OP17-046 (deck) [PlayerTurn_Action]

the recording offers pick OP17-046 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -80 `{"card":-80,"kind":"click"}` |  |
| pick card -200 `{"card":-200,"kind":"click"}` |  |

### Game 32 (recordings-1.45b/32.json.gz)

Decision 46 (sim step 46), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -290 `{"card":-290,"kind":"click"}` |  |
| pick card -440 `{"card":-440,"kind":"click"}` |  |
| pick card -70 `{"card":-70,"kind":"click"}` |  |
| pick card -270 `{"card":-270,"kind":"click"}` |  |

### Game 33 (recordings-1.45b/33.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 80 `{"card":80,"kind":"click"}` |  |
| pick card 300 `{"card":300,"kind":"click"}` |  |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 470 `{"card":470,"kind":"click"}` |  |

### Game 34 (recordings-1.45b/34.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -440 `{"card":-440,"kind":"click"}` |  |
| pick card -140 `{"card":-140,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |
| pick card -430 `{"card":-430,"kind":"click"}` |  |

### Game 35 (recordings-1.45b/35.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-049 (deck) [PlayerTurn_Action]

the recording offers pick OP17-049 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -80 `{"card":-80,"kind":"click"}` |  |
| pick card -300 `{"card":-300,"kind":"click"}` |  |

### Game 36 (recordings-1.45b/36.json.gz)

Decision 78 (sim step 78), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -290 `{"card":-290,"kind":"click"}` |  |
| pick card -70 `{"card":-70,"kind":"click"}` |  |
| pick card -420 `{"card":-420,"kind":"click"}` |  |

### Game 37 (recordings-1.45b/37.json.gz)

Decision 18 (sim step 18), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 300 `{"card":300,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 410 `{"card":410,"kind":"click"}` |  |

### Game 38 (recordings-1.45b/38.json.gz)

Decision 9 (sim step 9), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -490 `{"card":-490,"kind":"click"}` |  |
| pick card -310 `{"card":-310,"kind":"click"}` |  |
| pick card -430 `{"card":-430,"kind":"click"}` |  |

### Game 39 (recordings-1.45b/39.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 120 `{"card":120,"kind":"click"}` |  |
| pick card 80 `{"card":80,"kind":"click"}` |  |
| pick card 210 `{"card":210,"kind":"click"}` |  |

### Game 40 (recordings-1.45b/40.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -370 `{"card":-370,"kind":"click"}` |  |
| pick card -20 `{"card":-20,"kind":"click"}` |  |
| pick card -420 `{"card":-420,"kind":"click"}` |  |

### Game 41 (recordings-1.45b/41.json.gz)

Decision 18 (sim step 18), Options: options: only the recording has pick OP17-052 (deck) [PlayerTurn_Action]

the recording offers pick OP17-052 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -320 `{"card":-320,"kind":"click"}` |  |
| pick card -120 `{"card":-120,"kind":"click"}` |  |

### Game 42 (recordings-1.45b/42.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-056 (deck) [PlayerTurn_Action]

the recording offers pick OP17-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 10 `{"card":10,"kind":"click"}` |  |
| pick card 470 `{"card":470,"kind":"click"}` |  |

### Game 43 (recordings-1.45b/43.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 210 `{"card":210,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 120 `{"card":120,"kind":"click"}` |  |

### Game 44 (recordings-1.45b/44.json.gz)

Decision 13 (sim step 13), Options: options: only the recording has pick OP17-055 (deck) [PlayerTurn_Action]

the recording offers pick OP17-055 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 370 `{"card":370,"kind":"click"}` |  |
| pick card 460 `{"card":460,"kind":"click"}` |  |

### Game 45 (recordings-1.45b/45.json.gz)

Decision 116 (sim step 116), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 450 `{"card":450,"kind":"click"}` |  |
| pick card 260 `{"card":260,"kind":"click"}` |  |
| pick card 340 `{"card":340,"kind":"click"}` |  |

### Game 46 (recordings-1.45b/46.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -30 `{"card":-30,"kind":"click"}` |  |
| pick card -110 `{"card":-110,"kind":"click"}` |  |
| pick card -180 `{"card":-180,"kind":"click"}` |  |

### Game 47 (recordings-1.45b/47.json.gz)

Decision 36 (sim step 36), Options: options: only the recording has pick OP17-056 (deck) [PlayerTurn_Action]

the recording offers pick OP17-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -500 `{"card":-500,"kind":"click"}` |  |
| pick card -490 `{"card":-490,"kind":"click"}` |  |

### Game 48 (recordings-1.45b/48.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-040 (deck) [PlayerTurn_Action]

the recording offers pick OP17-040 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 410 `{"card":410,"kind":"click"}` |  |
| pick card 320 `{"card":320,"kind":"click"}` |  |

### Game 49 (recordings-1.45b/49.json.gz)

Decision 11 (sim step 11), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 120 `{"card":120,"kind":"click"}` |  |
| pick card 340 `{"card":340,"kind":"click"}` |  |
| pick card 470 `{"card":470,"kind":"click"}` |  |
| pick card 310 `{"card":310,"kind":"click"}` |  |

### Game 50 (recordings-1.45b/50.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -400 `{"card":-400,"kind":"click"}` |  |
| pick card -200 `{"card":-200,"kind":"click"}` |  |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -430 `{"card":-430,"kind":"click"}` |  |

### Game 51 (recordings-1.45b/51.json.gz)

Decision 21 (sim step 21), Options: options: only the recording has pick OP17-048 (deck) [PlayerTurn_Action]

the recording offers pick OP17-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -80 `{"card":-80,"kind":"click"}` |  |
| pick card -360 `{"card":-360,"kind":"click"}` |  |

### Game 52 (recordings-1.45b/52.json.gz)

Decision 52 (sim step 52), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -370 `{"card":-370,"kind":"click"}` |  |
| pick card -290 `{"card":-290,"kind":"click"}` |  |
| pick card -110 `{"card":-110,"kind":"click"}` |  |

### Game 53 (recordings-1.45b/53.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 80 `{"card":80,"kind":"click"}` |  |
| pick card 100 `{"card":100,"kind":"click"}` |  |
| pick card 310 `{"card":310,"kind":"click"}` |  |

### Game 54 (recordings-1.45b/54.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-054 (deck) [PlayerTurn_Action]

the recording offers pick OP17-054 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 220 `{"card":220,"kind":"click"}` |  |
| pick card 150 `{"card":150,"kind":"click"}` |  |

### Game 55 (recordings-1.45b/55.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-048 (deck) [PlayerTurn_Action]

the recording offers pick OP17-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -120 `{"card":-120,"kind":"click"}` |  |
| pick card -370 `{"card":-370,"kind":"click"}` |  |

### Game 56 (recordings-1.45b/56.json.gz)

Decision 18 (sim step 18), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -10 `{"card":-10,"kind":"click"}` |  |
| pick card -120 `{"card":-120,"kind":"click"}` |  |
| pick card -110 `{"card":-110,"kind":"click"}` |  |
| pick card -250 `{"card":-250,"kind":"click"}` |  |

### Game 57 (recordings-1.45b/57.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 240 `{"card":240,"kind":"click"}` |  |
| pick card 440 `{"card":440,"kind":"click"}` |  |
| pick card 430 `{"card":430,"kind":"click"}` |  |

### Game 58 (recordings-1.45b/58.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -150 `{"card":-150,"kind":"click"}` |  |
| pick card -290 `{"card":-290,"kind":"click"}` |  |
| pick card -180 `{"card":-180,"kind":"click"}` |  |

### Game 59 (recordings-1.45b/59.json.gz)

Decision 81 (sim step 81), Options: options: only the recording has pick ST25-001 (deck) [Life_ActivateTrigger]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 200 `{"card":200,"kind":"click"}` |  |
| pick card 180 `{"card":180,"kind":"click"}` |  |
| pick card 90 `{"card":90,"kind":"click"}` |  |

### Game 60 (recordings-1.45b/60.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -100 `{"card":-100,"kind":"click"}` |  |
| pick card -160 `{"card":-160,"kind":"click"}` |  |
| pick card -50 `{"card":-50,"kind":"click"}` |  |

### Game 62 (recordings-1.45b/62.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -160 `{"card":-160,"kind":"click"}` |  |
| pick card -10 `{"card":-10,"kind":"click"}` |  |
| pick card -450 `{"card":-450,"kind":"click"}` |  |

### Game 63 (recordings-1.45b/63.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 390 `{"card":390,"kind":"click"}` |  |
| pick card 20 `{"card":20,"kind":"click"}` |  |
| pick card 40 `{"card":40,"kind":"click"}` |  |

### Game 64 (recordings-1.45b/64.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-049 (deck) [PlayerTurn_Action]

the recording offers pick OP17-049 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 340 `{"card":340,"kind":"click"}` |  |
| pick card 280 `{"card":280,"kind":"click"}` |  |

### Game 65 (recordings-1.45b/65.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 140 `{"card":140,"kind":"click"}` |  |
| pick card 280 `{"card":280,"kind":"click"}` |  |

### Game 66 (recordings-1.45b/66.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick OP17-054 (deck) [PlayerTurn_Action]

the recording offers pick OP17-054 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 410 `{"card":410,"kind":"click"}` |  |
| pick card 170 `{"card":170,"kind":"click"}` |  |

### Game 67 (recordings-1.45b/67.json.gz)

Decision 14 (sim step 14), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 430 `{"card":430,"kind":"click"}` |  |
| pick card 50 `{"card":50,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 300 `{"card":300,"kind":"click"}` |  |

### Game 68 (recordings-1.45b/68.json.gz)

Decision 120 (sim step 120), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -80 `{"card":-80,"kind":"click"}` |  |
| pick card -370 `{"card":-370,"kind":"click"}` |  |
| pick card -450 `{"card":-450,"kind":"click"}` |  |

### Game 69 (recordings-1.45b/69.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 20 `{"card":20,"kind":"click"}` |  |
| pick card 310 `{"card":310,"kind":"click"}` |  |
| pick card 450 `{"card":450,"kind":"click"}` |  |

### Game 70 (recordings-1.45b/70.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -380 `{"card":-380,"kind":"click"}` |  |
| pick card -220 `{"card":-220,"kind":"click"}` |  |
| pick card -130 `{"card":-130,"kind":"click"}` |  |

### Game 71 (recordings-1.45b/71.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 60 `{"card":60,"kind":"click"}` |  |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |

### Game 72 (recordings-1.45b/72.json.gz)

Decision 59 (sim step 59), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -140 `{"card":-140,"kind":"click"}` |  |
| pick card -90 `{"card":-90,"kind":"click"}` |  |
| pick card -80 `{"card":-80,"kind":"click"}` |  |
| pick card -400 `{"card":-400,"kind":"click"}` |  |

### Game 73 (recordings-1.45b/73.json.gz)

Decision 13 (sim step 13), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 70 `{"card":70,"kind":"click"}` |  |
| pick card 260 `{"card":260,"kind":"click"}` |  |
| pick card 470 `{"card":470,"kind":"click"}` |  |
| pick card 130 `{"card":130,"kind":"click"}` |  |

### Game 74 (recordings-1.45b/74.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -10 `{"card":-10,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |
| pick card -210 `{"card":-210,"kind":"click"}` |  |

### Game 75 (recordings-1.45b/75.json.gz)

Decision 46 (sim step 46), Options: options: only the recording has pick OP17-046 (deck) [PlayerTurn_Action]

the recording offers pick OP17-046 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -190 `{"card":-190,"kind":"click"}` |  |
| pick card -180 `{"card":-180,"kind":"click"}` |  |

### Game 76 (recordings-1.45b/76.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -130 `{"card":-130,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |
| pick card -20 `{"card":-20,"kind":"click"}` |  |

### Game 77 (recordings-1.45b/77.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 150 `{"card":150,"kind":"click"}` |  |
| pick card 380 `{"card":380,"kind":"click"}` |  |
| pick card 460 `{"card":460,"kind":"click"}` |  |

### Game 78 (recordings-1.45b/78.json.gz)

Decision 23 (sim step 23), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -250 `{"card":-250,"kind":"click"}` |  |
| pick card -260 `{"card":-260,"kind":"click"}` |  |
| pick card -70 `{"card":-70,"kind":"click"}` |  |

### Game 79 (recordings-1.45b/79.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-045 (deck) [PlayerTurn_Action]

the recording offers pick OP17-045 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -40 `{"card":-40,"kind":"click"}` |  |
| pick card -80 `{"card":-80,"kind":"click"}` |  |

### Game 80 (recordings-1.45b/80.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -130 `{"card":-130,"kind":"click"}` |  |
| pick card -150 `{"card":-150,"kind":"click"}` |  |
| pick card -70 `{"card":-70,"kind":"click"}` |  |

### Game 81 (recordings-1.45b/81.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 360 `{"card":360,"kind":"click"}` |  |
| pick card 390 `{"card":390,"kind":"click"}` |  |
| pick card 200 `{"card":200,"kind":"click"}` |  |

### Game 82 (recordings-1.45b/82.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -500 `{"card":-500,"kind":"click"}` |  |
| pick card -490 `{"card":-490,"kind":"click"}` |  |
| pick card -150 `{"card":-150,"kind":"click"}` |  |
| pick card -220 `{"card":-220,"kind":"click"}` |  |

### Game 83 (recordings-1.45b/83.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 420 `{"card":420,"kind":"click"}` |  |
| pick card 40 `{"card":40,"kind":"click"}` |  |
| pick card 300 `{"card":300,"kind":"click"}` |  |

### Game 84 (recordings-1.45b/84.json.gz)

Decision 109 (sim step 109), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -380 `{"card":-380,"kind":"click"}` |  |
| pick card -310 `{"card":-310,"kind":"click"}` |  |

### Game 85 (recordings-1.45b/85.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 10 `{"card":10,"kind":"click"}` |  |
| pick card 160 `{"card":160,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |

### Game 86 (recordings-1.45b/86.json.gz)

Decision 12 (sim step 12), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -110 `{"card":-110,"kind":"click"}` |  |
| pick card -430 `{"card":-430,"kind":"click"}` |  |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -270 `{"card":-270,"kind":"click"}` |  |

### Game 87 (recordings-1.45b/87.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 390 `{"card":390,"kind":"click"}` |  |
| pick card 400 `{"card":400,"kind":"click"}` |  |
| pick card 240 `{"card":240,"kind":"click"}` |  |

### Game 88 (recordings-1.45b/88.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -190 `{"card":-190,"kind":"click"}` |  |
| pick card -260 `{"card":-260,"kind":"click"}` |  |

### Game 89 (recordings-1.45b/89.json.gz)

Decision 201 (sim step 201), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 340 `{"card":340,"kind":"click"}` |  |
| pick card 330 `{"card":330,"kind":"click"}` |  |
| pick card 500 `{"card":500,"kind":"click"}` |  |

### Game 90 (recordings-1.45b/90.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -350 `{"card":-350,"kind":"click"}` |  |
| pick card -40 `{"card":-40,"kind":"click"}` |  |
| pick card -360 `{"card":-360,"kind":"click"}` |  |
| pick card -460 `{"card":-460,"kind":"click"}` |  |

### Game 92 (recordings-1.45b/92.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -360 `{"card":-360,"kind":"click"}` |  |
| pick card -340 `{"card":-340,"kind":"click"}` |  |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -220 `{"card":-220,"kind":"click"}` |  |

### Game 93 (recordings-1.45b/93.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 290 `{"card":290,"kind":"click"}` |  |
| pick card 200 `{"card":200,"kind":"click"}` |  |
| pick card 210 `{"card":210,"kind":"click"}` |  |

### Game 94 (recordings-1.45b/94.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -240 `{"card":-240,"kind":"click"}` |  |
| pick card -200 `{"card":-200,"kind":"click"}` |  |
| pick card -370 `{"card":-370,"kind":"click"}` |  |

### Game 95 (recordings-1.45b/95.json.gz)

Decision 89 (sim step 89), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 310 `{"card":310,"kind":"click"}` |  |
| pick card 280 `{"card":280,"kind":"click"}` |  |
| pick card 450 `{"card":450,"kind":"click"}` |  |

### Game 96 (recordings-1.45b/96.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -30 `{"card":-30,"kind":"click"}` |  |
| pick card -320 `{"card":-320,"kind":"click"}` |  |
| pick card -140 `{"card":-140,"kind":"click"}` |  |

### Game 97 (recordings-1.45b/97.json.gz)

Decision 39 (sim step 39), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 410 `{"card":410,"kind":"click"}` |  |
| pick card 210 `{"card":210,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |

### Game 98 (recordings-1.45b/98.json.gz)

Decision 143 (sim step 143), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -140 `{"card":-140,"kind":"click"}` |  |
| pick card -470 `{"card":-470,"kind":"click"}` |  |
| pick card -180 `{"card":-180,"kind":"click"}` |  |

### Game 99 (recordings-1.45b/99.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 220 `{"card":220,"kind":"click"}` |  |
| pick card 310 `{"card":310,"kind":"click"}` |  |
| pick card 210 `{"card":210,"kind":"click"}` |  |

### Game 100 (recordings-1.45b/100.json.gz)

Decision 89 (sim step 89), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -280 `{"card":-280,"kind":"click"}` |  |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -330 `{"card":-330,"kind":"click"}` |  |

### Game 101 (recordings-1.45b/101.json.gz)

Decision 25 (sim step 25), Options: options: only the recording has pick OP17-045 (deck) [PlayerTurn_Action]

the recording offers pick OP17-045 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -200 `{"card":-200,"kind":"click"}` |  |
| pick card -70 `{"card":-70,"kind":"click"}` |  |

### Game 102 (recordings-1.45b/102.json.gz)

Decision 46 (sim step 46), Options: options: only the recording has pick OP17-118 (deck) [PlayerTurn_Action]

the recording offers pick OP17-118 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 230 `{"card":230,"kind":"click"}` |  |
| pick card 400 `{"card":400,"kind":"click"}` |  |

### Game 103 (recordings-1.45b/103.json.gz)

Decision 13 (sim step 13), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 50 `{"card":50,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 260 `{"card":260,"kind":"click"}` |  |
| pick card 330 `{"card":330,"kind":"click"}` |  |

### Game 104 (recordings-1.45b/104.json.gz)

Decision 63 (sim step 63), Options: options: only the recording has pick OP17-049 (deck) [PlayerTurn_Action]

the recording offers pick OP17-049 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 250 `{"card":250,"kind":"click"}` |  |
| pick card 300 `{"card":300,"kind":"click"}` |  |

### Game 106 (recordings-1.45b/106.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -440 `{"card":-440,"kind":"click"}` |  |
| pick card -270 `{"card":-270,"kind":"click"}` |  |
| pick card -20 `{"card":-20,"kind":"click"}` |  |
| pick card -320 `{"card":-320,"kind":"click"}` |  |

### Game 107 (recordings-1.45b/107.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-046 (deck) [PlayerTurn_Action]

the recording offers pick OP17-046 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -200 `{"card":-200,"kind":"click"}` |  |
| pick card -190 `{"card":-190,"kind":"click"}` |  |

### Game 108 (recordings-1.45b/108.json.gz)

Decision 38 (sim step 38), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -340 `{"card":-340,"kind":"click"}` |  |
| pick card -210 `{"card":-210,"kind":"click"}` |  |
| pick card -390 `{"card":-390,"kind":"click"}` |  |

### Game 109 (recordings-1.45b/109.json.gz)

Decision 109 (sim step 109), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 30 `{"card":30,"kind":"click"}` |  |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 470 `{"card":470,"kind":"click"}` |  |

### Game 110 (recordings-1.45b/110.json.gz)

Decision 14 (sim step 14), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -310 `{"card":-310,"kind":"click"}` |  |
| pick card -90 `{"card":-90,"kind":"click"}` |  |
| pick card -50 `{"card":-50,"kind":"click"}` |  |

### Game 111 (recordings-1.45b/111.json.gz)

Decision 60 (sim step 60), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 280 `{"card":280,"kind":"click"}` |  |
| pick card 290 `{"card":290,"kind":"click"}` |  |
| pick card 370 `{"card":370,"kind":"click"}` |  |

### Game 112 (recordings-1.45b/112.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-056 (deck) [PlayerTurn_Action]

the recording offers pick OP17-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 460 `{"card":460,"kind":"click"}` |  |
| pick card 480 `{"card":480,"kind":"click"}` |  |

### Game 113 (recordings-1.45b/113.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 330 `{"card":330,"kind":"click"}` |  |
| pick card 410 `{"card":410,"kind":"click"}` |  |

### Game 114 (recordings-1.45b/114.json.gz)

Decision 116 (sim step 116), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -90 `{"card":-90,"kind":"click"}` |  |
| pick card -500 `{"card":-500,"kind":"click"}` |  |
| pick card -440 `{"card":-440,"kind":"click"}` |  |

### Game 115 (recordings-1.45b/115.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 260 `{"card":260,"kind":"click"}` |  |
| pick card 20 `{"card":20,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |

### Game 117 (recordings-1.45b/117.json.gz)

Decision 140 (sim step 140), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 20 `{"card":20,"kind":"click"}` |  |
| pick card 360 `{"card":360,"kind":"click"}` |  |
| pick card 160 `{"card":160,"kind":"click"}` |  |

### Game 118 (recordings-1.45b/118.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick EB05-028 (deck) [PlayerTurn_Action]

the recording offers pick EB05-028 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 120 `{"card":120,"kind":"click"}` |  |
| pick card 250 `{"card":250,"kind":"click"}` |  |

### Game 119 (recordings-1.45b/119.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 160 `{"card":160,"kind":"click"}` |  |
| pick card 360 `{"card":360,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |

### Game 120 (recordings-1.45b/120.json.gz)

Decision 19 (sim step 19), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -300 `{"card":-300,"kind":"click"}` |  |
| pick card -490 `{"card":-490,"kind":"click"}` |  |
| pick card -360 `{"card":-360,"kind":"click"}` |  |
| pick card -500 `{"card":-500,"kind":"click"}` |  |

### Game 121 (recordings-1.45b/121.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 50 `{"card":50,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 220 `{"card":220,"kind":"click"}` |  |

### Game 122 (recordings-1.45b/122.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -270 `{"card":-270,"kind":"click"}` |  |
| pick card -400 `{"card":-400,"kind":"click"}` |  |
| pick card -230 `{"card":-230,"kind":"click"}` |  |
| pick card -190 `{"card":-190,"kind":"click"}` |  |

### Game 123 (recordings-1.45b/123.json.gz)

Decision 75 (sim step 75), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 30 `{"card":30,"kind":"click"}` |  |
| pick card 280 `{"card":280,"kind":"click"}` |  |
| pick card 310 `{"card":310,"kind":"click"}` |  |

### Game 125 (recordings-1.45b/125.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 70 `{"card":70,"kind":"click"}` |  |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 380 `{"card":380,"kind":"click"}` |  |

### Game 126 (recordings-1.45b/126.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -400 `{"card":-400,"kind":"click"}` |  |
| pick card -110 `{"card":-110,"kind":"click"}` |  |
| pick card -50 `{"card":-50,"kind":"click"}` |  |

### Game 127 (recordings-1.45b/127.json.gz)

Decision 47 (sim step 47), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 190 `{"card":190,"kind":"click"}` |  |
| pick card 90 `{"card":90,"kind":"click"}` |  |
| pick card 30 `{"card":30,"kind":"click"}` |  |

### Game 128 (recordings-1.45b/128.json.gz)

Decision 33 (sim step 33), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -10 `{"card":-10,"kind":"click"}` |  |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -290 `{"card":-290,"kind":"click"}` |  |

### Game 129 (recordings-1.45b/129.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 370 `{"card":370,"kind":"click"}` |  |
| pick card 420 `{"card":420,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |

### Game 130 (recordings-1.45b/130.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -300 `{"card":-300,"kind":"click"}` |  |
| pick card -10 `{"card":-10,"kind":"click"}` |  |
| pick card -130 `{"card":-130,"kind":"click"}` |  |

### Game 131 (recordings-1.45b/131.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 120 `{"card":120,"kind":"click"}` |  |
| pick card 170 `{"card":170,"kind":"click"}` |  |
| pick card 260 `{"card":260,"kind":"click"}` |  |

### Game 132 (recordings-1.45b/132.json.gz)

Decision 18 (sim step 18), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -440 `{"card":-440,"kind":"click"}` |  |
| pick card -180 `{"card":-180,"kind":"click"}` |  |
| pick card -380 `{"card":-380,"kind":"click"}` |  |
| pick card -230 `{"card":-230,"kind":"click"}` |  |

### Game 133 (recordings-1.45b/133.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 430 `{"card":430,"kind":"click"}` |  |
| pick card 410 `{"card":410,"kind":"click"}` |  |

### Game 134 (recordings-1.45b/134.json.gz)

Decision 44 (sim step 44), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -460 `{"card":-460,"kind":"click"}` |  |
| pick card -250 `{"card":-250,"kind":"click"}` |  |
| pick card -400 `{"card":-400,"kind":"click"}` |  |

### Game 135 (recordings-1.45b/135.json.gz)

Decision 48 (sim step 48), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 310 `{"card":310,"kind":"click"}` |  |
| pick card 400 `{"card":400,"kind":"click"}` |  |
| pick card 70 `{"card":70,"kind":"click"}` |  |

### Game 136 (recordings-1.45b/136.json.gz)

Decision 14 (sim step 14), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -170 `{"card":-170,"kind":"click"}` |  |
| pick card -450 `{"card":-450,"kind":"click"}` |  |
| pick card -390 `{"card":-390,"kind":"click"}` |  |

### Game 137 (recordings-1.45b/137.json.gz)

Decision 20 (sim step 20), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 190 `{"card":190,"kind":"click"}` |  |
| pick card 90 `{"card":90,"kind":"click"}` |  |
| pick card 180 `{"card":180,"kind":"click"}` |  |

### Game 138 (recordings-1.45b/138.json.gz)

Decision 11 (sim step 11), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -460 `{"card":-460,"kind":"click"}` |  |
| pick card -390 `{"card":-390,"kind":"click"}` |  |
| pick card -190 `{"card":-190,"kind":"click"}` |  |
| pick card -160 `{"card":-160,"kind":"click"}` |  |

### Game 139 (recordings-1.45b/139.json.gz)

Decision 12 (sim step 12), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 200 `{"card":200,"kind":"click"}` |  |
| pick card 430 `{"card":430,"kind":"click"}` |  |
| pick card 460 `{"card":460,"kind":"click"}` |  |

### Game 140 (recordings-1.45b/140.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -70 `{"card":-70,"kind":"click"}` |  |
| pick card -160 `{"card":-160,"kind":"click"}` |  |

### Game 141 (recordings-1.45b/141.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 50 `{"card":50,"kind":"click"}` |  |
| pick card 430 `{"card":430,"kind":"click"}` |  |
| pick card 140 `{"card":140,"kind":"click"}` |  |

### Game 142 (recordings-1.45b/142.json.gz)

Decision 14 (sim step 14), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -310 `{"card":-310,"kind":"click"}` |  |
| pick card -430 `{"card":-430,"kind":"click"}` |  |
| pick card -500 `{"card":-500,"kind":"click"}` |  |

### Game 143 (recordings-1.45b/143.json.gz)

Decision 11 (sim step 11), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 240 `{"card":240,"kind":"click"}` |  |
| pick card 170 `{"card":170,"kind":"click"}` |  |
| pick card 210 `{"card":210,"kind":"click"}` |  |

### Game 144 (recordings-1.45b/144.json.gz)

Decision 23 (sim step 23), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -380 `{"card":-380,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |
| pick card -470 `{"card":-470,"kind":"click"}` |  |

### Game 145 (recordings-1.45b/145.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 480 `{"card":480,"kind":"click"}` |  |
| pick card 180 `{"card":180,"kind":"click"}` |  |
| pick card 190 `{"card":190,"kind":"click"}` |  |

### Game 146 (recordings-1.45b/146.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -330 `{"card":-330,"kind":"click"}` |  |
| pick card -270 `{"card":-270,"kind":"click"}` |  |
| pick card -30 `{"card":-30,"kind":"click"}` |  |

### Game 147 (recordings-1.45b/147.json.gz)

Decision 76 (sim step 76), Options: options: only the recording has pick OP17-055 (deck) [PlayerTurn_Action]

the recording offers pick OP17-055 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -440 `{"card":-440,"kind":"click"}` |  |
| pick card -450 `{"card":-450,"kind":"click"}` |  |

### Game 148 (recordings-1.45b/148.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick OP17-045 (deck) [PlayerTurn_Action]

the recording offers pick OP17-045 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 400 `{"card":400,"kind":"click"}` |  |
| pick card 60 `{"card":60,"kind":"click"}` |  |

### Game 149 (recordings-1.45b/149.json.gz)

Decision 14 (sim step 14), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 390 `{"card":390,"kind":"click"}` |  |
| pick card 480 `{"card":480,"kind":"click"}` |  |
| pick card 80 `{"card":80,"kind":"click"}` |  |

### Game 150 (recordings-1.45b/150.json.gz)

Decision 16 (sim step 16), Options: options: only the recording has pick OP17-049 (deck) [PlayerTurn_Action]

the recording offers pick OP17-049 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 20 `{"card":20,"kind":"click"}` |  |
| pick card 280 `{"card":280,"kind":"click"}` |  |

### Game 151 (recordings-1.45b/151.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 180 `{"card":180,"kind":"click"}` |  |
| pick card 300 `{"card":300,"kind":"click"}` |  |
| pick card 470 `{"card":470,"kind":"click"}` |  |
| pick card 200 `{"card":200,"kind":"click"}` |  |

### Game 152 (recordings-1.45b/152.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -430 `{"card":-430,"kind":"click"}` |  |
| pick card -400 `{"card":-400,"kind":"click"}` |  |
| pick card -90 `{"card":-90,"kind":"click"}` |  |

### Game 153 (recordings-1.45b/153.json.gz)

Decision 10 (sim step 10), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 460 `{"card":460,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |
| pick card 350 `{"card":350,"kind":"click"}` |  |

### Game 154 (recordings-1.45b/154.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -170 `{"card":-170,"kind":"click"}` |  |
| pick card -140 `{"card":-140,"kind":"click"}` |  |
| pick card -150 `{"card":-150,"kind":"click"}` |  |

### Game 155 (recordings-1.45b/155.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-118 (deck) [PlayerTurn_Action]

the recording offers pick OP17-118 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -70 `{"card":-70,"kind":"click"}` |  |
| pick card -400 `{"card":-400,"kind":"click"}` |  |

### Game 156 (recordings-1.45b/156.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -190 `{"card":-190,"kind":"click"}` |  |
| pick card -340 `{"card":-340,"kind":"click"}` |  |
| pick card -310 `{"card":-310,"kind":"click"}` |  |
| pick card -230 `{"card":-230,"kind":"click"}` |  |

### Game 157 (recordings-1.45b/157.json.gz)

Decision 141 (sim step 141), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 80 `{"card":80,"kind":"click"}` |  |

### Game 158 (recordings-1.45b/158.json.gz)

Decision 88 (sim step 88), Options: options: only the recording has pick OP17-045 (deck) [PlayerTurn_Action]

the recording offers pick OP17-045 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 30 `{"card":30,"kind":"click"}` |  |
| pick card 60 `{"card":60,"kind":"click"}` |  |

### Game 159 (recordings-1.45b/159.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-056 (deck) [PlayerTurn_Action]

the recording offers pick OP17-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -210 `{"card":-210,"kind":"click"}` |  |
| pick card -500 `{"card":-500,"kind":"click"}` |  |

### Game 160 (recordings-1.45b/160.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-056 (deck) [PlayerTurn_Action]

the recording offers pick OP17-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 230 `{"card":230,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |

### Game 161 (recordings-1.45b/161.json.gz)

Decision 16 (sim step 16), Options: options: only the recording has pick OP17-044 (deck) [PlayerTurn_Action]

the recording offers pick OP17-044 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -60 `{"card":-60,"kind":"click"}` |  |
| pick card -220 `{"card":-220,"kind":"click"}` |  |

### Game 162 (recordings-1.45b/162.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -310 `{"card":-310,"kind":"click"}` |  |
| pick card -30 `{"card":-30,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |

### Game 163 (recordings-1.45b/163.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 400 `{"card":400,"kind":"click"}` |  |
| pick card 340 `{"card":340,"kind":"click"}` |  |
| pick card 190 `{"card":190,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |

### Game 164 (recordings-1.45b/164.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-056 (deck) [PlayerTurn_Action]

the recording offers pick OP17-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 80 `{"card":80,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |

### Game 165 (recordings-1.45b/165.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 330 `{"card":330,"kind":"click"}` |  |
| pick card 60 `{"card":60,"kind":"click"}` |  |
| pick card 260 `{"card":260,"kind":"click"}` |  |

### Game 166 (recordings-1.45b/166.json.gz)

Decision 12 (sim step 12), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -500 `{"card":-500,"kind":"click"}` |  |
| pick card -180 `{"card":-180,"kind":"click"}` |  |
| pick card -200 `{"card":-200,"kind":"click"}` |  |
| pick card -210 `{"card":-210,"kind":"click"}` |  |

### Game 167 (recordings-1.45b/167.json.gz)

Decision 89 (sim step 89), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 430 `{"card":430,"kind":"click"}` |  |
| pick card 150 `{"card":150,"kind":"click"}` |  |
| pick card 50 `{"card":50,"kind":"click"}` |  |

### Game 168 (recordings-1.45b/168.json.gz)

Decision 20 (sim step 20), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -500 `{"card":-500,"kind":"click"}` |  |
| pick card -480 `{"card":-480,"kind":"click"}` |  |
| pick card -430 `{"card":-430,"kind":"click"}` |  |

### Game 169 (recordings-1.45b/169.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 340 `{"card":340,"kind":"click"}` |  |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 200 `{"card":200,"kind":"click"}` |  |
| pick card 30 `{"card":30,"kind":"click"}` |  |

### Game 170 (recordings-1.45b/170.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-055 (deck) [PlayerTurn_Action]

the recording offers pick OP17-055 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 400 `{"card":400,"kind":"click"}` |  |
| pick card 460 `{"card":460,"kind":"click"}` |  |

### Game 171 (recordings-1.45b/171.json.gz)

Decision 31 (sim step 31), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 260 `{"card":260,"kind":"click"}` |  |
| pick card 320 `{"card":320,"kind":"click"}` |  |
| pick card 230 `{"card":230,"kind":"click"}` |  |
| pick card 220 `{"card":220,"kind":"click"}` |  |

### Game 172 (recordings-1.45b/172.json.gz)

Decision 69 (sim step 69), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -490 `{"card":-490,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |

### Game 173 (recordings-1.45b/173.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 240 `{"card":240,"kind":"click"}` |  |
| pick card 480 `{"card":480,"kind":"click"}` |  |
| pick card 50 `{"card":50,"kind":"click"}` |  |

### Game 174 (recordings-1.45b/174.json.gz)

Decision 38 (sim step 38), Options: options: only the recording has pick OP17-046 (deck) [PlayerTurn_Action]

the recording offers pick OP17-046 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 480 `{"card":480,"kind":"click"}` |  |
| pick card 180 `{"card":180,"kind":"click"}` |  |

### Game 175 (recordings-1.45b/175.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 30 `{"card":30,"kind":"click"}` |  |
| pick card 440 `{"card":440,"kind":"click"}` |  |
| pick card 50 `{"card":50,"kind":"click"}` |  |
| pick card 470 `{"card":470,"kind":"click"}` |  |

### Game 177 (recordings-1.45b/177.json.gz)

Decision 107 (sim step 107), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 30 `{"card":30,"kind":"click"}` |  |
| pick card 440 `{"card":440,"kind":"click"}` |  |
| pick card 450 `{"card":450,"kind":"click"}` |  |

### Game 178 (recordings-1.45b/178.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -370 `{"card":-370,"kind":"click"}` |  |
| pick card -280 `{"card":-280,"kind":"click"}` |  |
| pick card -170 `{"card":-170,"kind":"click"}` |  |
| pick card -250 `{"card":-250,"kind":"click"}` |  |

### Game 179 (recordings-1.45b/179.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 180 `{"card":180,"kind":"click"}` |  |
| pick card 430 `{"card":430,"kind":"click"}` |  |
| pick card 60 `{"card":60,"kind":"click"}` |  |

### Game 180 (recordings-1.45b/180.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick OP17-048 (deck) [PlayerTurn_Action]

the recording offers pick OP17-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 350 `{"card":350,"kind":"click"}` |  |

### Game 181 (recordings-1.45b/181.json.gz)

Decision 51 (sim step 51), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 430 `{"card":430,"kind":"click"}` |  |
| pick card 280 `{"card":280,"kind":"click"}` |  |
| pick card 180 `{"card":180,"kind":"click"}` |  |

### Game 182 (recordings-1.45b/182.json.gz)

Decision 39 (sim step 39), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -300 `{"card":-300,"kind":"click"}` |  |
| pick card -80 `{"card":-80,"kind":"click"}` |  |
| pick card -40 `{"card":-40,"kind":"click"}` |  |

### Game 183 (recordings-1.45b/183.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 480 `{"card":480,"kind":"click"}` |  |
| pick card 370 `{"card":370,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |

### Game 184 (recordings-1.45b/184.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -400 `{"card":-400,"kind":"click"}` |  |
| pick card -160 `{"card":-160,"kind":"click"}` |  |
| pick card -380 `{"card":-380,"kind":"click"}` |  |

### Game 185 (recordings-1.45b/185.json.gz)

Decision 86 (sim step 86), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 340 `{"card":340,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 460 `{"card":460,"kind":"click"}` |  |

### Game 186 (recordings-1.45b/186.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -340 `{"card":-340,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |
| pick card -210 `{"card":-210,"kind":"click"}` |  |

### Game 187 (recordings-1.45b/187.json.gz)

Decision 21 (sim step 21), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 290 `{"card":290,"kind":"click"}` |  |
| pick card 210 `{"card":210,"kind":"click"}` |  |
| pick card 220 `{"card":220,"kind":"click"}` |  |

### Game 188 (recordings-1.45b/188.json.gz)

Decision 44 (sim step 44), Options: options: only the recording has pick OP17-052 (deck) [PlayerTurn_Action]

the recording offers pick OP17-052 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 310 `{"card":310,"kind":"click"}` |  |
| pick card 130 `{"card":130,"kind":"click"}` |  |

### Game 189 (recordings-1.45b/189.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 450 `{"card":450,"kind":"click"}` |  |
| pick card 360 `{"card":360,"kind":"click"}` |  |
| pick card 340 `{"card":340,"kind":"click"}` |  |

### Game 190 (recordings-1.45b/190.json.gz)

Decision 66 (sim step 66), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -330 `{"card":-330,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |
| pick card -50 `{"card":-50,"kind":"click"}` |  |

### Game 192 (recordings-1.45b/192.json.gz)

Decision 27 (sim step 27), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -340 `{"card":-340,"kind":"click"}` |  |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -420 `{"card":-420,"kind":"click"}` |  |

### Game 193 (recordings-1.45b/193.json.gz)

Decision 38 (sim step 38), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 20 `{"card":20,"kind":"click"}` |  |
| pick card 170 `{"card":170,"kind":"click"}` |  |
| pick card 230 `{"card":230,"kind":"click"}` |  |
| pick card 290 `{"card":290,"kind":"click"}` |  |

### Game 195 (recordings-1.45b/195.json.gz)

Decision 111 (sim step 111), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 300 `{"card":300,"kind":"click"}` |  |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 220 `{"card":220,"kind":"click"}` |  |

### Game 196 (recordings-1.45b/196.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -280 `{"card":-280,"kind":"click"}` |  |
| pick card -390 `{"card":-390,"kind":"click"}` |  |
| pick card -40 `{"card":-40,"kind":"click"}` |  |

### Game 197 (recordings-1.45b/197.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 390 `{"card":390,"kind":"click"}` |  |
| pick card 220 `{"card":220,"kind":"click"}` |  |
| pick card 330 `{"card":330,"kind":"click"}` |  |

### Game 198 (recordings-1.45b/198.json.gz)

Decision 65 (sim step 65), Options: options: only the recording has pick OP17-044 (deck) [PlayerTurn_Action]

the recording offers pick OP17-044 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 20 `{"card":20,"kind":"click"}` |  |
| pick card 220 `{"card":220,"kind":"click"}` |  |

### Game 199 (recordings-1.45b/199.json.gz)

Decision 59 (sim step 59), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 210 `{"card":210,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |
| pick card 60 `{"card":60,"kind":"click"}` |  |

### Game 200 (recordings-1.45b/200.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -190 `{"card":-190,"kind":"click"}` |  |
| pick card -260 `{"card":-260,"kind":"click"}` |  |
| pick card -410 `{"card":-410,"kind":"click"}` |  |

### Game 201 (recordings-1.45b/201.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 250 `{"card":250,"kind":"click"}` |  |
| pick card 80 `{"card":80,"kind":"click"}` |  |
| pick card 440 `{"card":440,"kind":"click"}` |  |

### Game 202 (recordings-1.45b/202.json.gz)

Decision 16 (sim step 16), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -150 `{"card":-150,"kind":"click"}` |  |
| pick card -480 `{"card":-480,"kind":"click"}` |  |
| pick card -430 `{"card":-430,"kind":"click"}` |  |
| pick card -330 `{"card":-330,"kind":"click"}` |  |

### Game 203 (recordings-1.45b/203.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 50 `{"card":50,"kind":"click"}` |  |
| pick card 310 `{"card":310,"kind":"click"}` |  |
| pick card 180 `{"card":180,"kind":"click"}` |  |

### Game 204 (recordings-1.45b/204.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -280 `{"card":-280,"kind":"click"}` |  |
| pick card -410 `{"card":-410,"kind":"click"}` |  |

### Game 205 (recordings-1.45b/205.json.gz)

Decision 103 (sim step 103), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 280 `{"card":280,"kind":"click"}` |  |
| pick card 450 `{"card":450,"kind":"click"}` |  |
| pick card 400 `{"card":400,"kind":"click"}` |  |

### Game 206 (recordings-1.45b/206.json.gz)

Decision 14 (sim step 14), Options: options: only the recording has pick OP08-051 (deck) [PlayerTurn_Action]

the recording offers pick OP08-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 390 `{"card":390,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |

### Game 207 (recordings-1.45b/207.json.gz)

Decision 24 (sim step 24), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 390 `{"card":390,"kind":"click"}` |  |
| pick card 400 `{"card":400,"kind":"click"}` |  |
| pick card 250 `{"card":250,"kind":"click"}` |  |
| pick card 450 `{"card":450,"kind":"click"}` |  |

### Game 208 (recordings-1.45b/208.json.gz)

Decision 90 (sim step 90), Options: options: only the recording has pick OP08-051 (deck) [PlayerTurn_Action]

the recording offers pick OP08-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |

### Game 209 (recordings-1.45b/209.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 490 `{"card":490,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |
| pick card 470 `{"card":470,"kind":"click"}` |  |

### Game 210 (recordings-1.45b/210.json.gz)

Decision 18 (sim step 18), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -240 `{"card":-240,"kind":"click"}` |  |
| pick card -210 `{"card":-210,"kind":"click"}` |  |
| pick card -400 `{"card":-400,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |

### Game 211 (recordings-1.45b/211.json.gz)

Decision 110 (sim step 110), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 440 `{"card":440,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |
| pick card 80 `{"card":80,"kind":"click"}` |  |

### Game 212 (recordings-1.45b/212.json.gz)

Decision 46 (sim step 46), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -460 `{"card":-460,"kind":"click"}` |  |
| pick card -290 `{"card":-290,"kind":"click"}` |  |
| pick card -400 `{"card":-400,"kind":"click"}` |  |
| pick card -280 `{"card":-280,"kind":"click"}` |  |

### Game 213 (recordings-1.45b/213.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 20 `{"card":20,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 350 `{"card":350,"kind":"click"}` |  |

### Game 214 (recordings-1.45b/214.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -430 `{"card":-430,"kind":"click"}` |  |
| pick card -220 `{"card":-220,"kind":"click"}` |  |
| pick card -150 `{"card":-150,"kind":"click"}` |  |

### Game 215 (recordings-1.45b/215.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-049 (deck) [PlayerTurn_Action]

the recording offers pick OP17-049 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -10 `{"card":-10,"kind":"click"}` |  |
| pick card -280 `{"card":-280,"kind":"click"}` |  |

### Game 216 (recordings-1.45b/216.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick OP17-044 (deck) [PlayerTurn_Action]

the recording offers pick OP17-044 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 170 `{"card":170,"kind":"click"}` |  |
| pick card 240 `{"card":240,"kind":"click"}` |  |

### Game 217 (recordings-1.45b/217.json.gz)

Decision 20 (sim step 20), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 70 `{"card":70,"kind":"click"}` |  |
| pick card 80 `{"card":80,"kind":"click"}` |  |
| pick card 290 `{"card":290,"kind":"click"}` |  |

### Game 218 (recordings-1.45b/218.json.gz)

Decision 19 (sim step 19), Options: options: only the recording has pick OP17-052 (deck) [PlayerTurn_Action]

the recording offers pick OP17-052 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 160 `{"card":160,"kind":"click"}` |  |
| pick card 100 `{"card":100,"kind":"click"}` |  |

### Game 220 (recordings-1.45b/220.json.gz)

Decision 42 (sim step 42), Options: options: only the recording has pick OP17-048 (deck) [PlayerTurn_Action]

the recording offers pick OP17-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 40 `{"card":40,"kind":"click"}` |  |
| pick card 370 `{"card":370,"kind":"click"}` |  |

### Game 221 (recordings-1.45b/221.json.gz)

Decision 103 (sim step 103), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 380 `{"card":380,"kind":"click"}` |  |
| pick card 230 `{"card":230,"kind":"click"}` |  |
| pick card 460 `{"card":460,"kind":"click"}` |  |

### Game 222 (recordings-1.45b/222.json.gz)

Decision 32 (sim step 32), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -350 `{"card":-350,"kind":"click"}` |  |
| pick card -30 `{"card":-30,"kind":"click"}` |  |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -320 `{"card":-320,"kind":"click"}` |  |

### Game 223 (recordings-1.45b/223.json.gz)

Decision 108 (sim step 108), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 10 `{"card":10,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 260 `{"card":260,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |

### Game 224 (recordings-1.45b/224.json.gz)

Decision 65 (sim step 65), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -120 `{"card":-120,"kind":"click"}` |  |
| pick card -470 `{"card":-470,"kind":"click"}` |  |
| pick card -400 `{"card":-400,"kind":"click"}` |  |
| pick card -460 `{"card":-460,"kind":"click"}` |  |

### Game 225 (recordings-1.45b/225.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 440 `{"card":440,"kind":"click"}` |  |
| pick card 470 `{"card":470,"kind":"click"}` |  |
| pick card 320 `{"card":320,"kind":"click"}` |  |

### Game 226 (recordings-1.45b/226.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -480 `{"card":-480,"kind":"click"}` |  |
| pick card -350 `{"card":-350,"kind":"click"}` |  |
| pick card -490 `{"card":-490,"kind":"click"}` |  |

### Game 227 (recordings-1.45b/227.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 400 `{"card":400,"kind":"click"}` |  |
| pick card 460 `{"card":460,"kind":"click"}` |  |
| pick card 290 `{"card":290,"kind":"click"}` |  |
| pick card 300 `{"card":300,"kind":"click"}` |  |

### Game 228 (recordings-1.45b/228.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -120 `{"card":-120,"kind":"click"}` |  |
| pick card -290 `{"card":-290,"kind":"click"}` |  |
| pick card -360 `{"card":-360,"kind":"click"}` |  |

### Game 229 (recordings-1.45b/229.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 220 `{"card":220,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 340 `{"card":340,"kind":"click"}` |  |
| pick card 480 `{"card":480,"kind":"click"}` |  |

### Game 230 (recordings-1.45b/230.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -100 `{"card":-100,"kind":"click"}` |  |
| pick card -240 `{"card":-240,"kind":"click"}` |  |
| pick card -480 `{"card":-480,"kind":"click"}` |  |
| pick card -170 `{"card":-170,"kind":"click"}` |  |

### Game 231 (recordings-1.45b/231.json.gz)

Decision 95 (sim step 95), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 410 `{"card":410,"kind":"click"}` |  |
| pick card 220 `{"card":220,"kind":"click"}` |  |
| pick card 230 `{"card":230,"kind":"click"}` |  |

### Game 232 (recordings-1.45b/232.json.gz)

Decision 58 (sim step 58), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -240 `{"card":-240,"kind":"click"}` |  |
| pick card -340 `{"card":-340,"kind":"click"}` |  |
| pick card -80 `{"card":-80,"kind":"click"}` |  |

### Game 233 (recordings-1.45b/233.json.gz)

Decision 25 (sim step 25), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 190 `{"card":190,"kind":"click"}` |  |
| pick card 350 `{"card":350,"kind":"click"}` |  |
| pick card 390 `{"card":390,"kind":"click"}` |  |
| pick card 120 `{"card":120,"kind":"click"}` |  |

### Game 234 (recordings-1.45b/234.json.gz)

Decision 25 (sim step 25), Options: options: only the recording has pick OP17-054 (deck) [PlayerTurn_Action]

the recording offers pick OP17-054 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 240 `{"card":240,"kind":"click"}` |  |
| pick card 150 `{"card":150,"kind":"click"}` |  |

### Game 235 (recordings-1.45b/235.json.gz)

Decision 16 (sim step 16), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 200 `{"card":200,"kind":"click"}` |  |
| pick card 120 `{"card":120,"kind":"click"}` |  |
| pick card 50 `{"card":50,"kind":"click"}` |  |

### Game 236 (recordings-1.45b/236.json.gz)

Decision 14 (sim step 14), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -180 `{"card":-180,"kind":"click"}` |  |
| pick card -450 `{"card":-450,"kind":"click"}` |  |
| pick card -250 `{"card":-250,"kind":"click"}` |  |
| pick card -70 `{"card":-70,"kind":"click"}` |  |

### Game 237 (recordings-1.45b/237.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 360 `{"card":360,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 80 `{"card":80,"kind":"click"}` |  |

### Game 238 (recordings-1.45b/238.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -380 `{"card":-380,"kind":"click"}` |  |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -500 `{"card":-500,"kind":"click"}` |  |

### Game 239 (recordings-1.45b/239.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 340 `{"card":340,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 30 `{"card":30,"kind":"click"}` |  |

### Game 240 (recordings-1.45b/240.json.gz)

Decision 28 (sim step 28), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -300 `{"card":-300,"kind":"click"}` |  |
| pick card -330 `{"card":-330,"kind":"click"}` |  |
| pick card -160 `{"card":-160,"kind":"click"}` |  |

### Game 241 (recordings-1.45b/241.json.gz)

Decision 40 (sim step 40), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 320 `{"card":320,"kind":"click"}` |  |
| pick card 190 `{"card":190,"kind":"click"}` |  |
| pick card 220 `{"card":220,"kind":"click"}` |  |
| pick card 440 `{"card":440,"kind":"click"}` |  |

### Game 242 (recordings-1.45b/242.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -210 `{"card":-210,"kind":"click"}` |  |
| pick card -320 `{"card":-320,"kind":"click"}` |  |
| pick card -490 `{"card":-490,"kind":"click"}` |  |

### Game 243 (recordings-1.45b/243.json.gz)

Decision 35 (sim step 35), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 20 `{"card":20,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |
| pick card 350 `{"card":350,"kind":"click"}` |  |

### Game 244 (recordings-1.45b/244.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -490 `{"card":-490,"kind":"click"}` |  |
| pick card -80 `{"card":-80,"kind":"click"}` |  |
| pick card -170 `{"card":-170,"kind":"click"}` |  |

### Game 245 (recordings-1.45b/245.json.gz)

Decision 64 (sim step 64), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 360 `{"card":360,"kind":"click"}` |  |
| pick card 470 `{"card":470,"kind":"click"}` |  |
| pick card 340 `{"card":340,"kind":"click"}` |  |

### Game 246 (recordings-1.45b/246.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -460 `{"card":-460,"kind":"click"}` |  |
| pick card -440 `{"card":-440,"kind":"click"}` |  |
| pick card -500 `{"card":-500,"kind":"click"}` |  |

### Game 247 (recordings-1.45b/247.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 150 `{"card":150,"kind":"click"}` |  |
| pick card 70 `{"card":70,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 210 `{"card":210,"kind":"click"}` |  |

### Game 248 (recordings-1.45b/248.json.gz)

Decision 56 (sim step 56), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -240 `{"card":-240,"kind":"click"}` |  |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -230 `{"card":-230,"kind":"click"}` |  |

### Game 249 (recordings-1.45b/249.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 160 `{"card":160,"kind":"click"}` |  |
| pick card 300 `{"card":300,"kind":"click"}` |  |
| pick card 240 `{"card":240,"kind":"click"}` |  |

### Game 250 (recordings-1.45b/250.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -320 `{"card":-320,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |
| pick card -430 `{"card":-430,"kind":"click"}` |  |

### Game 251 (recordings-1.45b/251.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 190 `{"card":190,"kind":"click"}` |  |
| pick card 220 `{"card":220,"kind":"click"}` |  |
| pick card 480 `{"card":480,"kind":"click"}` |  |

### Game 252 (recordings-1.45b/252.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -320 `{"card":-320,"kind":"click"}` |  |
| pick card -310 `{"card":-310,"kind":"click"}` |  |
| pick card -290 `{"card":-290,"kind":"click"}` |  |

### Game 253 (recordings-1.45b/253.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 80 `{"card":80,"kind":"click"}` |  |
| pick card 420 `{"card":420,"kind":"click"}` |  |
| pick card 150 `{"card":150,"kind":"click"}` |  |

### Game 254 (recordings-1.45b/254.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -280 `{"card":-280,"kind":"click"}` |  |
| pick card -320 `{"card":-320,"kind":"click"}` |  |

### Game 255 (recordings-1.45b/255.json.gz)

Decision 32 (sim step 32), Options: options: only the recording has pick EB05-021 (deck) [Life_ActivateTrigger]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 450 `{"card":450,"kind":"click"}` |  |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 390 `{"card":390,"kind":"click"}` |  |

### Game 256 (recordings-1.45b/256.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -490 `{"card":-490,"kind":"click"}` |  |
| pick card -120 `{"card":-120,"kind":"click"}` |  |
| pick card -460 `{"card":-460,"kind":"click"}` |  |

### Game 257 (recordings-1.45b/257.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 70 `{"card":70,"kind":"click"}` |  |
| pick card 440 `{"card":440,"kind":"click"}` |  |
| pick card 220 `{"card":220,"kind":"click"}` |  |

### Game 258 (recordings-1.45b/258.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -220 `{"card":-220,"kind":"click"}` |  |
| pick card -40 `{"card":-40,"kind":"click"}` |  |
| pick card -90 `{"card":-90,"kind":"click"}` |  |

### Game 259 (recordings-1.45b/259.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 230 `{"card":230,"kind":"click"}` |  |
| pick card 260 `{"card":260,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |

### Game 260 (recordings-1.45b/260.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-044 (deck) [PlayerTurn_Action]

the recording offers pick OP17-044 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 220 `{"card":220,"kind":"click"}` |  |

### Game 261 (recordings-1.45b/261.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 90 `{"card":90,"kind":"click"}` |  |

### Game 262 (recordings-1.45b/262.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -310 `{"card":-310,"kind":"click"}` |  |
| pick card -40 `{"card":-40,"kind":"click"}` |  |
| pick card -240 `{"card":-240,"kind":"click"}` |  |

### Game 263 (recordings-1.45b/263.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 410 `{"card":410,"kind":"click"}` |  |
| pick card 50 `{"card":50,"kind":"click"}` |  |
| pick card 30 `{"card":30,"kind":"click"}` |  |

### Game 264 (recordings-1.45b/264.json.gz)

Decision 67 (sim step 67), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -80 `{"card":-80,"kind":"click"}` |  |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -300 `{"card":-300,"kind":"click"}` |  |

### Game 265 (recordings-1.45b/265.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 300 `{"card":300,"kind":"click"}` |  |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |

### Game 266 (recordings-1.45b/266.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -80 `{"card":-80,"kind":"click"}` |  |
| pick card -450 `{"card":-450,"kind":"click"}` |  |
| pick card -320 `{"card":-320,"kind":"click"}` |  |

### Game 267 (recordings-1.45b/267.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 250 `{"card":250,"kind":"click"}` |  |
| pick card 230 `{"card":230,"kind":"click"}` |  |
| pick card 20 `{"card":20,"kind":"click"}` |  |

### Game 268 (recordings-1.45b/268.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -100 `{"card":-100,"kind":"click"}` |  |
| pick card -350 `{"card":-350,"kind":"click"}` |  |
| pick card -460 `{"card":-460,"kind":"click"}` |  |

### Game 269 (recordings-1.45b/269.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 240 `{"card":240,"kind":"click"}` |  |
| pick card 60 `{"card":60,"kind":"click"}` |  |

### Game 270 (recordings-1.45b/270.json.gz)

Decision 141 (sim step 141), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -310 `{"card":-310,"kind":"click"}` |  |
| pick card -470 `{"card":-470,"kind":"click"}` |  |

### Game 271 (recordings-1.45b/271.json.gz)

Decision 152 (sim step 152), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 300 `{"card":300,"kind":"click"}` |  |
| pick card 80 `{"card":80,"kind":"click"}` |  |
| pick card 60 `{"card":60,"kind":"click"}` |  |

### Game 272 (recordings-1.45b/272.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-118 (deck) [PlayerTurn_Action]

the recording offers pick OP17-118 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 100 `{"card":100,"kind":"click"}` |  |
| pick card 420 `{"card":420,"kind":"click"}` |  |

### Game 273 (recordings-1.45b/273.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 180 `{"card":180,"kind":"click"}` |  |
| pick card 430 `{"card":430,"kind":"click"}` |  |
| pick card 20 `{"card":20,"kind":"click"}` |  |

### Game 274 (recordings-1.45b/274.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -420 `{"card":-420,"kind":"click"}` |  |
| pick card -170 `{"card":-170,"kind":"click"}` |  |
| pick card -110 `{"card":-110,"kind":"click"}` |  |

### Game 275 (recordings-1.45b/275.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 10 `{"card":10,"kind":"click"}` |  |
| pick card 250 `{"card":250,"kind":"click"}` |  |
| pick card 120 `{"card":120,"kind":"click"}` |  |

### Game 276 (recordings-1.45b/276.json.gz)

Decision 50 (sim step 50), Options: options: only the recording has pick OP17-046 (deck) [PlayerTurn_Action]

the recording offers pick OP17-046 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 180 `{"card":180,"kind":"click"}` |  |

### Game 277 (recordings-1.45b/277.json.gz)

Decision 23 (sim step 23), Options: options: only the recording has pick ST25-001 (deck) [Life_ActivateTrigger]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 450 `{"card":450,"kind":"click"}` |  |
| pick card 30 `{"card":30,"kind":"click"}` |  |
| pick card 90 `{"card":90,"kind":"click"}` |  |

### Game 278 (recordings-1.45b/278.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -60 `{"card":-60,"kind":"click"}` |  |
| pick card -140 `{"card":-140,"kind":"click"}` |  |
| pick card -480 `{"card":-480,"kind":"click"}` |  |

### Game 279 (recordings-1.45b/279.json.gz)

Decision 69 (sim step 69), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 440 `{"card":440,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 20 `{"card":20,"kind":"click"}` |  |

### Game 280 (recordings-1.45b/280.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -500 `{"card":-500,"kind":"click"}` |  |
| pick card -240 `{"card":-240,"kind":"click"}` |  |
| pick card -310 `{"card":-310,"kind":"click"}` |  |

### Game 281 (recordings-1.45b/281.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-052 (deck) [PlayerTurn_Action]

the recording offers pick OP17-052 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -460 `{"card":-460,"kind":"click"}` |  |
| pick card -110 `{"card":-110,"kind":"click"}` |  |

### Game 282 (recordings-1.45b/282.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -70 `{"card":-70,"kind":"click"}` |  |
| pick card -320 `{"card":-320,"kind":"click"}` |  |
| pick card -310 `{"card":-310,"kind":"click"}` |  |

### Game 283 (recordings-1.45b/283.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 170 `{"card":170,"kind":"click"}` |  |
| pick card 140 `{"card":140,"kind":"click"}` |  |
| pick card 370 `{"card":370,"kind":"click"}` |  |

### Game 284 (recordings-1.45b/284.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -240 `{"card":-240,"kind":"click"}` |  |
| pick card -250 `{"card":-250,"kind":"click"}` |  |
| pick card -450 `{"card":-450,"kind":"click"}` |  |

### Game 285 (recordings-1.45b/285.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 490 `{"card":490,"kind":"click"}` |  |
| pick card 230 `{"card":230,"kind":"click"}` |  |
| pick card 480 `{"card":480,"kind":"click"}` |  |

### Game 286 (recordings-1.45b/286.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -300 `{"card":-300,"kind":"click"}` |  |
| pick card -40 `{"card":-40,"kind":"click"}` |  |
| pick card -320 `{"card":-320,"kind":"click"}` |  |

### Game 287 (recordings-1.45b/287.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 240 `{"card":240,"kind":"click"}` |  |
| pick card 360 `{"card":360,"kind":"click"}` |  |
| pick card 140 `{"card":140,"kind":"click"}` |  |

### Game 288 (recordings-1.45b/288.json.gz)

Decision 44 (sim step 44), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -180 `{"card":-180,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |
| pick card -500 `{"card":-500,"kind":"click"}` |  |

### Game 289 (recordings-1.45b/289.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 160 `{"card":160,"kind":"click"}` |  |
| pick card 60 `{"card":60,"kind":"click"}` |  |
| pick card 280 `{"card":280,"kind":"click"}` |  |

### Game 290 (recordings-1.45b/290.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -160 `{"card":-160,"kind":"click"}` |  |
| pick card -270 `{"card":-270,"kind":"click"}` |  |
| pick card -110 `{"card":-110,"kind":"click"}` |  |

### Game 291 (recordings-1.45b/291.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-118 (deck) [PlayerTurn_Action]

the recording offers pick OP17-118 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -280 `{"card":-280,"kind":"click"}` |  |
| pick card -420 `{"card":-420,"kind":"click"}` |  |

### Game 292 (recordings-1.45b/292.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -30 `{"card":-30,"kind":"click"}` |  |
| pick card -500 `{"card":-500,"kind":"click"}` |  |
| pick card -290 `{"card":-290,"kind":"click"}` |  |

### Game 294 (recordings-1.45b/294.json.gz)

Decision 111 (sim step 111), Options: options: only the recording has pick OP17-044 (deck) [PlayerTurn_Action]

the recording offers pick OP17-044 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 350 `{"card":350,"kind":"click"}` |  |
| pick card 240 `{"card":240,"kind":"click"}` |  |

### Game 295 (recordings-1.45b/295.json.gz)

Decision 17 (sim step 17), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 40 `{"card":40,"kind":"click"}` |  |
| pick card 200 `{"card":200,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |

### Game 296 (recordings-1.45b/296.json.gz)

Decision 57 (sim step 57), Options: options: only the recording has pick OP17-052 (deck) [PlayerTurn_Action]

the recording offers pick OP17-052 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 260 `{"card":260,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |

### Game 297 (recordings-1.45b/297.json.gz)

Decision 30 (sim step 30), Options: options: only the recording has pick EB05-028 (deck) [PlayerTurn_Action]

the recording offers pick EB05-028 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -430 `{"card":-430,"kind":"click"}` |  |
| pick card -260 `{"card":-260,"kind":"click"}` |  |

### Game 298 (recordings-1.45b/298.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -230 `{"card":-230,"kind":"click"}` |  |
| pick card -360 `{"card":-360,"kind":"click"}` |  |
| pick card -150 `{"card":-150,"kind":"click"}` |  |

### Game 299 (recordings-1.45b/299.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 400 `{"card":400,"kind":"click"}` |  |
| pick card 330 `{"card":330,"kind":"click"}` |  |

### Game 300 (recordings-1.45b/300.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -30 `{"card":-30,"kind":"click"}` |  |
| pick card -170 `{"card":-170,"kind":"click"}` |  |
| pick card -440 `{"card":-440,"kind":"click"}` |  |

### Game 301 (recordings-1.45b/301.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 480 `{"card":480,"kind":"click"}` |  |
| pick card 20 `{"card":20,"kind":"click"}` |  |
| pick card 90 `{"card":90,"kind":"click"}` |  |

### Game 302 (recordings-1.45b/302.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -120 `{"card":-120,"kind":"click"}` |  |
| pick card -320 `{"card":-320,"kind":"click"}` |  |
| pick card -40 `{"card":-40,"kind":"click"}` |  |

### Game 303 (recordings-1.45b/303.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 210 `{"card":210,"kind":"click"}` |  |
| pick card 300 `{"card":300,"kind":"click"}` |  |
| pick card 470 `{"card":470,"kind":"click"}` |  |

### Game 304 (recordings-1.45b/304.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-048 (deck) [PlayerTurn_Action]

the recording offers pick OP17-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 50 `{"card":50,"kind":"click"}` |  |
| pick card 380 `{"card":380,"kind":"click"}` |  |

### Game 305 (recordings-1.45b/305.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 430 `{"card":430,"kind":"click"}` |  |
| pick card 220 `{"card":220,"kind":"click"}` |  |
| pick card 370 `{"card":370,"kind":"click"}` |  |

### Game 306 (recordings-1.45b/306.json.gz)

Decision 50 (sim step 50), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -470 `{"card":-470,"kind":"click"}` |  |
| pick card -170 `{"card":-170,"kind":"click"}` |  |
| pick card -330 `{"card":-330,"kind":"click"}` |  |

### Game 307 (recordings-1.45b/307.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 440 `{"card":440,"kind":"click"}` |  |
| pick card 260 `{"card":260,"kind":"click"}` |  |
| pick card 250 `{"card":250,"kind":"click"}` |  |

### Game 308 (recordings-1.45b/308.json.gz)

Decision 12 (sim step 12), Options: options: only the recording has pick OP09-051 (deck) [Life_ActivateTrigger]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -250 `{"card":-250,"kind":"click"}` |  |
| pick card -40 `{"card":-40,"kind":"click"}` |  |
| pick card -420 `{"card":-420,"kind":"click"}` |  |

### Game 309 (recordings-1.45b/309.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 410 `{"card":410,"kind":"click"}` |  |
| pick card 430 `{"card":430,"kind":"click"}` |  |
| pick card 280 `{"card":280,"kind":"click"}` |  |

### Game 310 (recordings-1.45b/310.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-118 (deck) [PlayerTurn_Action]

the recording offers pick OP17-118 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 400 `{"card":400,"kind":"click"}` |  |

### Game 311 (recordings-1.45b/311.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 290 `{"card":290,"kind":"click"}` |  |
| pick card 260 `{"card":260,"kind":"click"}` |  |

### Game 312 (recordings-1.45b/312.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-052 (deck) [PlayerTurn_Action]

the recording offers pick OP17-052 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 470 `{"card":470,"kind":"click"}` |  |
| pick card 130 `{"card":130,"kind":"click"}` |  |

### Game 313 (recordings-1.45b/313.json.gz)

Decision 90 (sim step 90), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 40 `{"card":40,"kind":"click"}` |  |
| pick card 210 `{"card":210,"kind":"click"}` |  |
| pick card 50 `{"card":50,"kind":"click"}` |  |

### Game 314 (recordings-1.45b/314.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -440 `{"card":-440,"kind":"click"}` |  |
| pick card -170 `{"card":-170,"kind":"click"}` |  |
| pick card -240 `{"card":-240,"kind":"click"}` |  |

### Game 315 (recordings-1.45b/315.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 470 `{"card":470,"kind":"click"}` |  |
| pick card 260 `{"card":260,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |

### Game 316 (recordings-1.45b/316.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-050 (deck) [PlayerTurn_Action]

the recording offers pick OP17-050 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 300 `{"card":300,"kind":"click"}` |  |
| pick card 40 `{"card":40,"kind":"click"}` |  |

### Game 317 (recordings-1.45b/317.json.gz)

Decision 134 (sim step 134), Options: options: only the recording has pick OP09-057 (deck) [Life_ActivateTrigger]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 80 `{"card":80,"kind":"click"}` |  |
| pick card 330 `{"card":330,"kind":"click"}` |  |
| pick card 480 `{"card":480,"kind":"click"}` |  |

### Game 318 (recordings-1.45b/318.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -440 `{"card":-440,"kind":"click"}` |  |
| pick card -340 `{"card":-340,"kind":"click"}` |  |

### Game 319 (recordings-1.45b/319.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 200 `{"card":200,"kind":"click"}` |  |
| pick card 230 `{"card":230,"kind":"click"}` |  |
| pick card 290 `{"card":290,"kind":"click"}` |  |

### Game 320 (recordings-1.45b/320.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -230 `{"card":-230,"kind":"click"}` |  |
| pick card -390 `{"card":-390,"kind":"click"}` |  |
| pick card -190 `{"card":-190,"kind":"click"}` |  |

### Game 321 (recordings-1.45b/321.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 160 `{"card":160,"kind":"click"}` |  |
| pick card 100 `{"card":100,"kind":"click"}` |  |
| pick card 330 `{"card":330,"kind":"click"}` |  |

### Game 322 (recordings-1.45b/322.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -260 `{"card":-260,"kind":"click"}` |  |
| pick card -30 `{"card":-30,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |

### Game 323 (recordings-1.45b/323.json.gz)

Decision 11 (sim step 11), Options: options: only the recording has pick OP17-045 (deck) [PlayerTurn_Action]

the recording offers pick OP17-045 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -160 `{"card":-160,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |

### Game 324 (recordings-1.45b/324.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -180 `{"card":-180,"kind":"click"}` |  |
| pick card -320 `{"card":-320,"kind":"click"}` |  |
| pick card -170 `{"card":-170,"kind":"click"}` |  |

### Game 325 (recordings-1.45b/325.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 140 `{"card":140,"kind":"click"}` |  |
| pick card 120 `{"card":120,"kind":"click"}` |  |
| pick card 310 `{"card":310,"kind":"click"}` |  |

### Game 326 (recordings-1.45b/326.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -500 `{"card":-500,"kind":"click"}` |  |
| pick card -170 `{"card":-170,"kind":"click"}` |  |
| pick card -190 `{"card":-190,"kind":"click"}` |  |

### Game 327 (recordings-1.45b/327.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 200 `{"card":200,"kind":"click"}` |  |
| pick card 170 `{"card":170,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |

### Game 328 (recordings-1.45b/328.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -230 `{"card":-230,"kind":"click"}` |  |
| pick card -220 `{"card":-220,"kind":"click"}` |  |
| pick card -380 `{"card":-380,"kind":"click"}` |  |

### Game 329 (recordings-1.45b/329.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 490 `{"card":490,"kind":"click"}` |  |
| pick card 120 `{"card":120,"kind":"click"}` |  |
| pick card 210 `{"card":210,"kind":"click"}` |  |

### Game 330 (recordings-1.45b/330.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -270 `{"card":-270,"kind":"click"}` |  |
| pick card -30 `{"card":-30,"kind":"click"}` |  |

### Game 331 (recordings-1.45b/331.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 150 `{"card":150,"kind":"click"}` |  |
| pick card 50 `{"card":50,"kind":"click"}` |  |
| pick card 420 `{"card":420,"kind":"click"}` |  |

### Game 332 (recordings-1.45b/332.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP08-051 (deck) [PlayerTurn_Action]

the recording offers pick OP08-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 320 `{"card":320,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |

### Game 333 (recordings-1.45b/333.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 470 `{"card":470,"kind":"click"}` |  |
| pick card 160 `{"card":160,"kind":"click"}` |  |
| pick card 310 `{"card":310,"kind":"click"}` |  |

### Game 334 (recordings-1.45b/334.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -240 `{"card":-240,"kind":"click"}` |  |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -150 `{"card":-150,"kind":"click"}` |  |

### Game 335 (recordings-1.45b/335.json.gz)

Decision 42 (sim step 42), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 50 `{"card":50,"kind":"click"}` |  |
| pick card 330 `{"card":330,"kind":"click"}` |  |
| pick card 300 `{"card":300,"kind":"click"}` |  |

### Game 336 (recordings-1.45b/336.json.gz)

Decision 13 (sim step 13), Options: options: only the recording has pick OP17-048 (deck) [PlayerTurn_Action]

the recording offers pick OP17-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 440 `{"card":440,"kind":"click"}` |  |
| pick card 350 `{"card":350,"kind":"click"}` |  |

### Game 337 (recordings-1.45b/337.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 340 `{"card":340,"kind":"click"}` |  |
| pick card 280 `{"card":280,"kind":"click"}` |  |
| pick card 90 `{"card":90,"kind":"click"}` |  |

### Game 338 (recordings-1.45b/338.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -90 `{"card":-90,"kind":"click"}` |  |
| pick card -350 `{"card":-350,"kind":"click"}` |  |
| pick card -490 `{"card":-490,"kind":"click"}` |  |

### Game 339 (recordings-1.45b/339.json.gz)

Decision 14 (sim step 14), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 120 `{"card":120,"kind":"click"}` |  |
| pick card 480 `{"card":480,"kind":"click"}` |  |

### Game 340 (recordings-1.45b/340.json.gz)

Decision 62 (sim step 62), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -360 `{"card":-360,"kind":"click"}` |  |
| pick card -250 `{"card":-250,"kind":"click"}` |  |
| pick card -270 `{"card":-270,"kind":"click"}` |  |

### Game 341 (recordings-1.45b/341.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |

### Game 342 (recordings-1.45b/342.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -200 `{"card":-200,"kind":"click"}` |  |
| pick card -170 `{"card":-170,"kind":"click"}` |  |
| pick card -350 `{"card":-350,"kind":"click"}` |  |

### Game 343 (recordings-1.45b/343.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 200 `{"card":200,"kind":"click"}` |  |
| pick card 420 `{"card":420,"kind":"click"}` |  |
| pick card 370 `{"card":370,"kind":"click"}` |  |

### Game 345 (recordings-1.45b/345.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-046 (deck) [PlayerTurn_Action]

the recording offers pick OP17-046 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -380 `{"card":-380,"kind":"click"}` |  |
| pick card -180 `{"card":-180,"kind":"click"}` |  |

### Game 346 (recordings-1.45b/346.json.gz)

Decision 40 (sim step 40), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -180 `{"card":-180,"kind":"click"}` |  |
| pick card -170 `{"card":-170,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |

### Game 347 (recordings-1.45b/347.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 240 `{"card":240,"kind":"click"}` |  |
| pick card 160 `{"card":160,"kind":"click"}` |  |
| pick card 300 `{"card":300,"kind":"click"}` |  |

### Game 348 (recordings-1.45b/348.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-054 (deck) [PlayerTurn_Action]

the recording offers pick OP17-054 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 170 `{"card":170,"kind":"click"}` |  |

### Game 349 (recordings-1.45b/349.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 350 `{"card":350,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |

### Game 350 (recordings-1.45b/350.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -120 `{"card":-120,"kind":"click"}` |  |
| pick card -130 `{"card":-130,"kind":"click"}` |  |

### Game 351 (recordings-1.45b/351.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 340 `{"card":340,"kind":"click"}` |  |
| pick card 150 `{"card":150,"kind":"click"}` |  |

### Game 352 (recordings-1.45b/352.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -270 `{"card":-270,"kind":"click"}` |  |
| pick card -150 `{"card":-150,"kind":"click"}` |  |
| pick card -30 `{"card":-30,"kind":"click"}` |  |

### Game 353 (recordings-1.45b/353.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 30 `{"card":30,"kind":"click"}` |  |
| pick card 240 `{"card":240,"kind":"click"}` |  |
| pick card 230 `{"card":230,"kind":"click"}` |  |

### Game 354 (recordings-1.45b/354.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -160 `{"card":-160,"kind":"click"}` |  |
| pick card -70 `{"card":-70,"kind":"click"}` |  |
| pick card -180 `{"card":-180,"kind":"click"}` |  |

### Game 355 (recordings-1.45b/355.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick EB05-021 (deck) [PlayerTurn_Action]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 210 `{"card":210,"kind":"click"}` |  |
| pick card 70 `{"card":70,"kind":"click"}` |  |
| pick card 400 `{"card":400,"kind":"click"}` |  |

### Game 356 (recordings-1.45b/356.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-049 (deck) [PlayerTurn_Action]

the recording offers pick OP17-049 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 220 `{"card":220,"kind":"click"}` |  |
| pick card 290 `{"card":290,"kind":"click"}` |  |

### Game 357 (recordings-1.45b/357.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 350 `{"card":350,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |
| pick card 470 `{"card":470,"kind":"click"}` |  |

### Game 358 (recordings-1.45b/358.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -180 `{"card":-180,"kind":"click"}` |  |
| pick card -220 `{"card":-220,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |

### Game 359 (recordings-1.45b/359.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 100 `{"card":100,"kind":"click"}` |  |
| pick card 350 `{"card":350,"kind":"click"}` |  |
| pick card 240 `{"card":240,"kind":"click"}` |  |

### Game 360 (recordings-1.45b/360.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -20 `{"card":-20,"kind":"click"}` |  |
| pick card -110 `{"card":-110,"kind":"click"}` |  |
| pick card -90 `{"card":-90,"kind":"click"}` |  |

### Game 361 (recordings-1.45b/361.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 470 `{"card":470,"kind":"click"}` |  |
| pick card 240 `{"card":240,"kind":"click"}` |  |

### Game 362 (recordings-1.45b/362.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -480 `{"card":-480,"kind":"click"}` |  |
| pick card -200 `{"card":-200,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |

### Game 363 (recordings-1.45b/363.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 470 `{"card":470,"kind":"click"}` |  |
| pick card 350 `{"card":350,"kind":"click"}` |  |
| pick card 180 `{"card":180,"kind":"click"}` |  |

### Game 364 (recordings-1.45b/364.json.gz)

Decision 66 (sim step 66), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -390 `{"card":-390,"kind":"click"}` |  |
| pick card -310 `{"card":-310,"kind":"click"}` |  |
| pick card -260 `{"card":-260,"kind":"click"}` |  |

### Game 365 (recordings-1.45b/365.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 340 `{"card":340,"kind":"click"}` |  |
| pick card 50 `{"card":50,"kind":"click"}` |  |
| pick card 30 `{"card":30,"kind":"click"}` |  |

### Game 366 (recordings-1.45b/366.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |
| pick card -330 `{"card":-330,"kind":"click"}` |  |

### Game 367 (recordings-1.45b/367.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 90 `{"card":90,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |

### Game 368 (recordings-1.45b/368.json.gz)

Decision 31 (sim step 31), Options: options: only the recording has pick OP17-055 (deck) [PlayerTurn_Action]

the recording offers pick OP17-055 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 460 `{"card":460,"kind":"click"}` |  |
| pick card 440 `{"card":440,"kind":"click"}` |  |

### Game 370 (recordings-1.45b/370.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -270 `{"card":-270,"kind":"click"}` |  |
| pick card -300 `{"card":-300,"kind":"click"}` |  |
| pick card -40 `{"card":-40,"kind":"click"}` |  |

### Game 371 (recordings-1.45b/371.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 240 `{"card":240,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 410 `{"card":410,"kind":"click"}` |  |

### Game 372 (recordings-1.45b/372.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -190 `{"card":-190,"kind":"click"}` |  |
| pick card -30 `{"card":-30,"kind":"click"}` |  |
| pick card -500 `{"card":-500,"kind":"click"}` |  |

### Game 373 (recordings-1.45b/373.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 420 `{"card":420,"kind":"click"}` |  |
| pick card 280 `{"card":280,"kind":"click"}` |  |
| pick card 500 `{"card":500,"kind":"click"}` |  |

### Game 374 (recordings-1.45b/374.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -150 `{"card":-150,"kind":"click"}` |  |
| pick card -80 `{"card":-80,"kind":"click"}` |  |
| pick card -220 `{"card":-220,"kind":"click"}` |  |

### Game 375 (recordings-1.45b/375.json.gz)

Decision 82 (sim step 82), Options: options: only the recording has pick OP17-056 (deck) [PlayerTurn_Action]

the recording offers pick OP17-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -470 `{"card":-470,"kind":"click"}` |  |
| pick card -490 `{"card":-490,"kind":"click"}` |  |

### Game 376 (recordings-1.45b/376.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-049 (deck) [PlayerTurn_Action]

the recording offers pick OP17-049 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 10 `{"card":10,"kind":"click"}` |  |
| pick card 290 `{"card":290,"kind":"click"}` |  |

### Game 377 (recordings-1.45b/377.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 90 `{"card":90,"kind":"click"}` |  |
| pick card 440 `{"card":440,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |

### Game 378 (recordings-1.45b/378.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -40 `{"card":-40,"kind":"click"}` |  |
| pick card -10 `{"card":-10,"kind":"click"}` |  |
| pick card -410 `{"card":-410,"kind":"click"}` |  |

### Game 379 (recordings-1.45b/379.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 10 `{"card":10,"kind":"click"}` |  |
| pick card 340 `{"card":340,"kind":"click"}` |  |
| pick card 330 `{"card":330,"kind":"click"}` |  |

### Game 380 (recordings-1.45b/380.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -350 `{"card":-350,"kind":"click"}` |  |
| pick card -70 `{"card":-70,"kind":"click"}` |  |
| pick card -330 `{"card":-330,"kind":"click"}` |  |

### Game 381 (recordings-1.45b/381.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 400 `{"card":400,"kind":"click"}` |  |
| pick card 100 `{"card":100,"kind":"click"}` |  |
| pick card 50 `{"card":50,"kind":"click"}` |  |

### Game 382 (recordings-1.45b/382.json.gz)

Decision 21 (sim step 21), Options: options: only the recording has pick OP09-056 (deck) [Life_ActivateTrigger]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -40 `{"card":-40,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |
| pick card -20 `{"card":-20,"kind":"click"}` |  |

### Game 383 (recordings-1.45b/383.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 160 `{"card":160,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 80 `{"card":80,"kind":"click"}` |  |

### Game 384 (recordings-1.45b/384.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-056 (deck) [PlayerTurn_Action]

the recording offers pick OP17-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 430 `{"card":430,"kind":"click"}` |  |
| pick card 500 `{"card":500,"kind":"click"}` |  |

### Game 385 (recordings-1.45b/385.json.gz)

Decision 51 (sim step 51), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 140 `{"card":140,"kind":"click"}` |  |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 200 `{"card":200,"kind":"click"}` |  |

### Game 386 (recordings-1.45b/386.json.gz)

Decision 23 (sim step 23), Options: options: only the recording has pick ST25-001 (deck) [Life_ActivateTrigger]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -270 `{"card":-270,"kind":"click"}` |  |
| pick card -240 `{"card":-240,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |

### Game 387 (recordings-1.45b/387.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 190 `{"card":190,"kind":"click"}` |  |
| pick card 30 `{"card":30,"kind":"click"}` |  |
| pick card 20 `{"card":20,"kind":"click"}` |  |

### Game 388 (recordings-1.45b/388.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -350 `{"card":-350,"kind":"click"}` |  |
| pick card -110 `{"card":-110,"kind":"click"}` |  |
| pick card -140 `{"card":-140,"kind":"click"}` |  |

### Game 389 (recordings-1.45b/389.json.gz)

Decision 8 (sim step 8), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 440 `{"card":440,"kind":"click"}` |  |
| pick card 310 `{"card":310,"kind":"click"}` |  |

### Game 390 (recordings-1.45b/390.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |
| pick card -490 `{"card":-490,"kind":"click"}` |  |

### Game 391 (recordings-1.45b/391.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-055 (deck) [PlayerTurn_Action]

the recording offers pick OP17-055 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -440 `{"card":-440,"kind":"click"}` |  |
| pick card -430 `{"card":-430,"kind":"click"}` |  |

### Game 392 (recordings-1.45b/392.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-049 (deck) [PlayerTurn_Action]

the recording offers pick OP17-049 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |

### Game 393 (recordings-1.45b/393.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 190 `{"card":190,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 310 `{"card":310,"kind":"click"}` |  |

### Game 394 (recordings-1.45b/394.json.gz)

Decision 27 (sim step 27), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -260 `{"card":-260,"kind":"click"}` |  |
| pick card -460 `{"card":-460,"kind":"click"}` |  |
| pick card -500 `{"card":-500,"kind":"click"}` |  |

### Game 395 (recordings-1.45b/395.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-048 (deck) [PlayerTurn_Action]

the recording offers pick OP17-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -500 `{"card":-500,"kind":"click"}` |  |
| pick card -360 `{"card":-360,"kind":"click"}` |  |

### Game 396 (recordings-1.45b/396.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-055 (deck) [PlayerTurn_Action]

the recording offers pick OP17-055 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 140 `{"card":140,"kind":"click"}` |  |
| pick card 440 `{"card":440,"kind":"click"}` |  |

### Game 397 (recordings-1.45b/397.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 120 `{"card":120,"kind":"click"}` |  |
| pick card 450 `{"card":450,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |

### Game 398 (recordings-1.45b/398.json.gz)

Decision 47 (sim step 47), Options: options: only the recording has pick OP16-056 (deck) [Life_ActivateTrigger]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -130 `{"card":-130,"kind":"click"}` |  |
| pick card -230 `{"card":-230,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |

### Game 399 (recordings-1.45b/399.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 100 `{"card":100,"kind":"click"}` |  |
| pick card 320 `{"card":320,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |

### Game 400 (recordings-1.45b/400.json.gz)

Decision 150 (sim step 150), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -350 `{"card":-350,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |
| pick card -480 `{"card":-480,"kind":"click"}` |  |

### Game 401 (recordings-1.45b/401.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 190 `{"card":190,"kind":"click"}` |  |
| pick card 70 `{"card":70,"kind":"click"}` |  |
| pick card 330 `{"card":330,"kind":"click"}` |  |

### Game 402 (recordings-1.45b/402.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -180 `{"card":-180,"kind":"click"}` |  |
| pick card -440 `{"card":-440,"kind":"click"}` |  |
| pick card -120 `{"card":-120,"kind":"click"}` |  |

### Game 403 (recordings-1.45b/403.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP08-051 (deck) [PlayerTurn_Action]

the recording offers pick OP08-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -430 `{"card":-430,"kind":"click"}` |  |
| pick card -30 `{"card":-30,"kind":"click"}` |  |

### Game 404 (recordings-1.45b/404.json.gz)

Decision 52 (sim step 52), Options: options: only the recording has pick OP17-052 (deck) [PlayerTurn_Action]

the recording offers pick OP17-052 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 100 `{"card":100,"kind":"click"}` |  |

### Game 405 (recordings-1.45b/405.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 250 `{"card":250,"kind":"click"}` |  |
| pick card 430 `{"card":430,"kind":"click"}` |  |
| pick card 130 `{"card":130,"kind":"click"}` |  |

### Game 406 (recordings-1.45b/406.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -120 `{"card":-120,"kind":"click"}` |  |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -280 `{"card":-280,"kind":"click"}` |  |

### Game 407 (recordings-1.45b/407.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 490 `{"card":490,"kind":"click"}` |  |
| pick card 300 `{"card":300,"kind":"click"}` |  |
| pick card 50 `{"card":50,"kind":"click"}` |  |

### Game 408 (recordings-1.45b/408.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -400 `{"card":-400,"kind":"click"}` |  |
| pick card -280 `{"card":-280,"kind":"click"}` |  |
| pick card -330 `{"card":-330,"kind":"click"}` |  |

### Game 409 (recordings-1.45b/409.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 170 `{"card":170,"kind":"click"}` |  |
| pick card 420 `{"card":420,"kind":"click"}` |  |
| pick card 150 `{"card":150,"kind":"click"}` |  |

### Game 410 (recordings-1.45b/410.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -60 `{"card":-60,"kind":"click"}` |  |
| pick card -250 `{"card":-250,"kind":"click"}` |  |
| pick card -140 `{"card":-140,"kind":"click"}` |  |

### Game 411 (recordings-1.45b/411.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 270 `{"card":270,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |
| pick card 140 `{"card":140,"kind":"click"}` |  |

### Game 412 (recordings-1.45b/412.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -10 `{"card":-10,"kind":"click"}` |  |
| pick card -250 `{"card":-250,"kind":"click"}` |  |
| pick card -430 `{"card":-430,"kind":"click"}` |  |

### Game 413 (recordings-1.45b/413.json.gz)

Decision 221 (sim step 221), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 170 `{"card":170,"kind":"click"}` |  |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 250 `{"card":250,"kind":"click"}` |  |

### Game 414 (recordings-1.45b/414.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -190 `{"card":-190,"kind":"click"}` |  |
| pick card -150 `{"card":-150,"kind":"click"}` |  |
| pick card -290 `{"card":-290,"kind":"click"}` |  |

### Game 415 (recordings-1.45b/415.json.gz)

Decision 17 (sim step 17), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 90 `{"card":90,"kind":"click"}` |  |
| pick card 20 `{"card":20,"kind":"click"}` |  |

### Game 416 (recordings-1.45b/416.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-046 (deck) [PlayerTurn_Action]

the recording offers pick OP17-046 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 100 `{"card":100,"kind":"click"}` |  |
| pick card 180 `{"card":180,"kind":"click"}` |  |

### Game 417 (recordings-1.45b/417.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 70 `{"card":70,"kind":"click"}` |  |
| pick card 200 `{"card":200,"kind":"click"}` |  |
| pick card 140 `{"card":140,"kind":"click"}` |  |

### Game 418 (recordings-1.45b/418.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -40 `{"card":-40,"kind":"click"}` |  |
| pick card -210 `{"card":-210,"kind":"click"}` |  |
| pick card -490 `{"card":-490,"kind":"click"}` |  |

### Game 419 (recordings-1.45b/419.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 220 `{"card":220,"kind":"click"}` |  |
| pick card 440 `{"card":440,"kind":"click"}` |  |
| pick card 350 `{"card":350,"kind":"click"}` |  |

### Game 420 (recordings-1.45b/420.json.gz)

Decision 35 (sim step 35), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -450 `{"card":-450,"kind":"click"}` |  |
| pick card -240 `{"card":-240,"kind":"click"}` |  |
| pick card -80 `{"card":-80,"kind":"click"}` |  |

### Game 421 (recordings-1.45b/421.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 460 `{"card":460,"kind":"click"}` |  |
| pick card 310 `{"card":310,"kind":"click"}` |  |
| pick card 70 `{"card":70,"kind":"click"}` |  |

### Game 422 (recordings-1.45b/422.json.gz)

Decision 44 (sim step 44), Options: options: only the recording has pick ST25-002 (deck) [Life_ActivateTrigger]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -420 `{"card":-420,"kind":"click"}` |  |
| pick card -370 `{"card":-370,"kind":"click"}` |  |
| pick card -140 `{"card":-140,"kind":"click"}` |  |

### Game 423 (recordings-1.45b/423.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 180 `{"card":180,"kind":"click"}` |  |
| pick card 230 `{"card":230,"kind":"click"}` |  |
| pick card 40 `{"card":40,"kind":"click"}` |  |

### Game 424 (recordings-1.45b/424.json.gz)

Decision 79 (sim step 79), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -200 `{"card":-200,"kind":"click"}` |  |
| pick card -170 `{"card":-170,"kind":"click"}` |  |
| pick card -260 `{"card":-260,"kind":"click"}` |  |

### Game 425 (recordings-1.45b/425.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 490 `{"card":490,"kind":"click"}` |  |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |

### Game 426 (recordings-1.45b/426.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -440 `{"card":-440,"kind":"click"}` |  |
| pick card -460 `{"card":-460,"kind":"click"}` |  |
| pick card -140 `{"card":-140,"kind":"click"}` |  |

### Game 427 (recordings-1.45b/427.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 80 `{"card":80,"kind":"click"}` |  |
| pick card 350 `{"card":350,"kind":"click"}` |  |
| pick card 500 `{"card":500,"kind":"click"}` |  |

### Game 428 (recordings-1.45b/428.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -30 `{"card":-30,"kind":"click"}` |  |
| pick card -270 `{"card":-270,"kind":"click"}` |  |
| pick card -50 `{"card":-50,"kind":"click"}` |  |

### Game 429 (recordings-1.45b/429.json.gz)

Decision 92 (sim step 92), Options: options: only the recording has pick OP09-048 (deck) [PlayerTurn_Action]

the recording offers pick OP09-048 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 10 `{"card":10,"kind":"click"}` |  |
| pick card 260 `{"card":260,"kind":"click"}` |  |
| pick card 230 `{"card":230,"kind":"click"}` |  |

### Game 430 (recordings-1.45b/430.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -70 `{"card":-70,"kind":"click"}` |  |
| pick card -10 `{"card":-10,"kind":"click"}` |  |
| pick card -270 `{"card":-270,"kind":"click"}` |  |

### Game 431 (recordings-1.45b/431.json.gz)

Decision 75 (sim step 75), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 320 `{"card":320,"kind":"click"}` |  |
| pick card 240 `{"card":240,"kind":"click"}` |  |
| pick card 130 `{"card":130,"kind":"click"}` |  |

### Game 432 (recordings-1.45b/432.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -220 `{"card":-220,"kind":"click"}` |  |
| pick card -200 `{"card":-200,"kind":"click"}` |  |
| pick card -360 `{"card":-360,"kind":"click"}` |  |

### Game 433 (recordings-1.45b/433.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 60 `{"card":60,"kind":"click"}` |  |
| pick card 440 `{"card":440,"kind":"click"}` |  |

### Game 434 (recordings-1.45b/434.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -170 `{"card":-170,"kind":"click"}` |  |
| pick card -160 `{"card":-160,"kind":"click"}` |  |
| pick card -180 `{"card":-180,"kind":"click"}` |  |

### Game 435 (recordings-1.45b/435.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 200 `{"card":200,"kind":"click"}` |  |
| pick card 60 `{"card":60,"kind":"click"}` |  |
| pick card 50 `{"card":50,"kind":"click"}` |  |

### Game 436 (recordings-1.45b/436.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -240 `{"card":-240,"kind":"click"}` |  |
| pick card -480 `{"card":-480,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |

### Game 437 (recordings-1.45b/437.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 460 `{"card":460,"kind":"click"}` |  |
| pick card 410 `{"card":410,"kind":"click"}` |  |

### Game 438 (recordings-1.45b/438.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -500 `{"card":-500,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |
| pick card -150 `{"card":-150,"kind":"click"}` |  |

### Game 439 (recordings-1.45b/439.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 320 `{"card":320,"kind":"click"}` |  |
| pick card 420 `{"card":420,"kind":"click"}` |  |
| pick card 500 `{"card":500,"kind":"click"}` |  |

### Game 440 (recordings-1.45b/440.json.gz)

Decision 49 (sim step 49), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -400 `{"card":-400,"kind":"click"}` |  |
| pick card -120 `{"card":-120,"kind":"click"}` |  |
| pick card -150 `{"card":-150,"kind":"click"}` |  |

### Game 441 (recordings-1.45b/441.json.gz)

Decision 7 (sim step 7), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 420 `{"card":420,"kind":"click"}` |  |
| pick card 440 `{"card":440,"kind":"click"}` |  |
| pick card 60 `{"card":60,"kind":"click"}` |  |

### Game 442 (recordings-1.45b/442.json.gz)

Decision 41 (sim step 41), Options: options: only the recording has pick EB05-021 (deck) [Life_ActivateTrigger]

the recording offers pick EB05-021 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -60 `{"card":-60,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |
| pick card -370 `{"card":-370,"kind":"click"}` |  |

### Game 443 (recordings-1.45b/443.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 320 `{"card":320,"kind":"click"}` |  |
| pick card 40 `{"card":40,"kind":"click"}` |  |
| pick card 130 `{"card":130,"kind":"click"}` |  |

### Game 444 (recordings-1.45b/444.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -110 `{"card":-110,"kind":"click"}` |  |
| pick card -270 `{"card":-270,"kind":"click"}` |  |

### Game 445 (recordings-1.45b/445.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 130 `{"card":130,"kind":"click"}` |  |
| pick card 200 `{"card":200,"kind":"click"}` |  |
| pick card 180 `{"card":180,"kind":"click"}` |  |

### Game 446 (recordings-1.45b/446.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -360 `{"card":-360,"kind":"click"}` |  |
| pick card -280 `{"card":-280,"kind":"click"}` |  |
| pick card -30 `{"card":-30,"kind":"click"}` |  |

### Game 447 (recordings-1.45b/447.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 210 `{"card":210,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |

### Game 448 (recordings-1.45b/448.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -290 `{"card":-290,"kind":"click"}` |  |
| pick card -10 `{"card":-10,"kind":"click"}` |  |
| pick card -140 `{"card":-140,"kind":"click"}` |  |

### Game 449 (recordings-1.45b/449.json.gz)

Decision 106 (sim step 106), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 330 `{"card":330,"kind":"click"}` |  |
| pick card 280 `{"card":280,"kind":"click"}` |  |
| pick card 70 `{"card":70,"kind":"click"}` |  |

### Game 450 (recordings-1.45b/450.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-054 (deck) [PlayerTurn_Action]

the recording offers pick OP17-054 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 170 `{"card":170,"kind":"click"}` |  |
| pick card 160 `{"card":160,"kind":"click"}` |  |

### Game 451 (recordings-1.45b/451.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick EB05-028 (deck) [PlayerTurn_Action]

the recording offers pick EB05-028 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -390 `{"card":-390,"kind":"click"}` |  |
| pick card -250 `{"card":-250,"kind":"click"}` |  |

### Game 452 (recordings-1.45b/452.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-050 (deck) [PlayerTurn_Action]

the recording offers pick OP17-050 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 340 `{"card":340,"kind":"click"}` |  |
| pick card 40 `{"card":40,"kind":"click"}` |  |

### Game 453 (recordings-1.45b/453.json.gz)

Decision 63 (sim step 63), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 100 `{"card":100,"kind":"click"}` |  |
| pick card 420 `{"card":420,"kind":"click"}` |  |
| pick card 180 `{"card":180,"kind":"click"}` |  |

### Game 454 (recordings-1.45b/454.json.gz)

Decision 75 (sim step 75), Options: options: only the recording has pick OP17-045 (deck) [PlayerTurn_Action]

the recording offers pick OP17-045 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 90 `{"card":90,"kind":"click"}` |  |
| pick card 70 `{"card":70,"kind":"click"}` |  |

### Game 455 (recordings-1.45b/455.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 70 `{"card":70,"kind":"click"}` |  |
| pick card 30 `{"card":30,"kind":"click"}` |  |
| pick card 80 `{"card":80,"kind":"click"}` |  |

### Game 456 (recordings-1.45b/456.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick P-084 (deck) [PlayerTurn_Action]

the recording offers pick P-084 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -260 `{"card":-260,"kind":"click"}` |  |
| pick card -150 `{"card":-150,"kind":"click"}` |  |
| pick card -310 `{"card":-310,"kind":"click"}` |  |

### Game 457 (recordings-1.45b/457.json.gz)

Decision 36 (sim step 36), Options: options: only the recording has pick OP17-054 (deck) [PlayerTurn_Action]

the recording offers pick OP17-054 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -270 `{"card":-270,"kind":"click"}` |  |
| pick card -150 `{"card":-150,"kind":"click"}` |  |

### Game 458 (recordings-1.45b/458.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -170 `{"card":-170,"kind":"click"}` |  |
| pick card -70 `{"card":-70,"kind":"click"}` |  |
| pick card -480 `{"card":-480,"kind":"click"}` |  |

### Game 459 (recordings-1.45b/459.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 280 `{"card":280,"kind":"click"}` |  |
| pick card 220 `{"card":220,"kind":"click"}` |  |
| pick card 250 `{"card":250,"kind":"click"}` |  |

### Game 460 (recordings-1.45b/460.json.gz)

Decision 6 (sim step 6), Options: options: only the recording has pick OP17-118 (deck) [PlayerTurn_Action]

the recording offers pick OP17-118 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 310 `{"card":310,"kind":"click"}` |  |
| pick card 400 `{"card":400,"kind":"click"}` |  |

### Game 461 (recordings-1.45b/461.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 180 `{"card":180,"kind":"click"}` |  |
| pick card 40 `{"card":40,"kind":"click"}` |  |
| pick card 340 `{"card":340,"kind":"click"}` |  |

### Game 462 (recordings-1.45b/462.json.gz)

Decision 91 (sim step 91), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -490 `{"card":-490,"kind":"click"}` |  |
| pick card -50 `{"card":-50,"kind":"click"}` |  |
| pick card -140 `{"card":-140,"kind":"click"}` |  |

### Game 463 (recordings-1.45b/463.json.gz)

Decision 37 (sim step 37), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 350 `{"card":350,"kind":"click"}` |  |
| pick card 500 `{"card":500,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |

### Game 465 (recordings-1.45b/465.json.gz)

Decision 24 (sim step 24), Options: options: only the recording has pick OP17-056 (deck) [PlayerTurn_Action]

the recording offers pick OP17-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -70 `{"card":-70,"kind":"click"}` |  |
| pick card -490 `{"card":-490,"kind":"click"}` |  |

### Game 466 (recordings-1.45b/466.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -30 `{"card":-30,"kind":"click"}` |  |
| pick card -210 `{"card":-210,"kind":"click"}` |  |
| pick card -330 `{"card":-330,"kind":"click"}` |  |

### Game 467 (recordings-1.45b/467.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 90 `{"card":90,"kind":"click"}` |  |
| pick card 350 `{"card":350,"kind":"click"}` |  |
| pick card 60 `{"card":60,"kind":"click"}` |  |

### Game 468 (recordings-1.45b/468.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-046 (deck) [PlayerTurn_Action]

the recording offers pick OP17-046 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 260 `{"card":260,"kind":"click"}` |  |
| pick card 200 `{"card":200,"kind":"click"}` |  |

### Game 469 (recordings-1.45b/469.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 20 `{"card":20,"kind":"click"}` |  |
| pick card 140 `{"card":140,"kind":"click"}` |  |
| pick card 430 `{"card":430,"kind":"click"}` |  |

### Game 470 (recordings-1.45b/470.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-001 (deck) [PlayerTurn_Action]

the recording offers pick ST25-001 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -190 `{"card":-190,"kind":"click"}` |  |
| pick card -500 `{"card":-500,"kind":"click"}` |  |
| pick card -110 `{"card":-110,"kind":"click"}` |  |

### Game 471 (recordings-1.45b/471.json.gz)

Decision 13 (sim step 13), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 110 `{"card":110,"kind":"click"}` |  |
| pick card 10 `{"card":10,"kind":"click"}` |  |
| pick card 200 `{"card":200,"kind":"click"}` |  |

### Game 472 (recordings-1.45b/472.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -410 `{"card":-410,"kind":"click"}` |  |
| pick card -430 `{"card":-430,"kind":"click"}` |  |
| pick card -490 `{"card":-490,"kind":"click"}` |  |

### Game 473 (recordings-1.45b/473.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-040 (deck) [PlayerTurn_Action]

the recording offers pick OP17-040 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -40 `{"card":-40,"kind":"click"}` |  |
| pick card -340 `{"card":-340,"kind":"click"}` |  |

### Game 474 (recordings-1.45b/474.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -280 `{"card":-280,"kind":"click"}` |  |
| pick card -20 `{"card":-20,"kind":"click"}` |  |
| pick card -70 `{"card":-70,"kind":"click"}` |  |

### Game 475 (recordings-1.45b/475.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-118 (deck) [PlayerTurn_Action]

the recording offers pick OP17-118 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -70 `{"card":-70,"kind":"click"}` |  |
| pick card -400 `{"card":-400,"kind":"click"}` |  |

### Game 476 (recordings-1.45b/476.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -340 `{"card":-340,"kind":"click"}` |  |
| pick card -80 `{"card":-80,"kind":"click"}` |  |
| pick card -450 `{"card":-450,"kind":"click"}` |  |

### Game 477 (recordings-1.45b/477.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 80 `{"card":80,"kind":"click"}` |  |
| pick card 140 `{"card":140,"kind":"click"}` |  |
| pick card 40 `{"card":40,"kind":"click"}` |  |

### Game 478 (recordings-1.45b/478.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -220 `{"card":-220,"kind":"click"}` |  |
| pick card -460 `{"card":-460,"kind":"click"}` |  |
| pick card -40 `{"card":-40,"kind":"click"}` |  |

### Game 479 (recordings-1.45b/479.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP17-054 (deck) [PlayerTurn_Action]

the recording offers pick OP17-054 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -390 `{"card":-390,"kind":"click"}` |  |
| pick card -160 `{"card":-160,"kind":"click"}` |  |

### Game 480 (recordings-1.45b/480.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -30 `{"card":-30,"kind":"click"}` |  |
| pick card -20 `{"card":-20,"kind":"click"}` |  |
| pick card -160 `{"card":-160,"kind":"click"}` |  |

### Game 481 (recordings-1.45b/481.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 480 `{"card":480,"kind":"click"}` |  |
| pick card 60 `{"card":60,"kind":"click"}` |  |
| pick card 40 `{"card":40,"kind":"click"}` |  |

### Game 482 (recordings-1.45b/482.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -440 `{"card":-440,"kind":"click"}` |  |
| pick card -40 `{"card":-40,"kind":"click"}` |  |
| pick card -290 `{"card":-290,"kind":"click"}` |  |

### Game 483 (recordings-1.45b/483.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 180 `{"card":180,"kind":"click"}` |  |
| pick card 420 `{"card":420,"kind":"click"}` |  |
| pick card 260 `{"card":260,"kind":"click"}` |  |

### Game 484 (recordings-1.45b/484.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP16-056 (deck) [PlayerTurn_Action]

the recording offers pick OP16-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -300 `{"card":-300,"kind":"click"}` |  |
| pick card -180 `{"card":-180,"kind":"click"}` |  |
| pick card -60 `{"card":-60,"kind":"click"}` |  |

### Game 485 (recordings-1.45b/485.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 170 `{"card":170,"kind":"click"}` |  |
| pick card 430 `{"card":430,"kind":"click"}` |  |
| pick card 20 `{"card":20,"kind":"click"}` |  |

### Game 486 (recordings-1.45b/486.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-049 (deck) [PlayerTurn_Action]

the recording offers pick OP17-049 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 340 `{"card":340,"kind":"click"}` |  |
| pick card 270 `{"card":270,"kind":"click"}` |  |

### Game 487 (recordings-1.45b/487.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-051 (deck) [PlayerTurn_Action]

the recording offers pick OP09-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 140 `{"card":140,"kind":"click"}` |  |
| pick card 220 `{"card":220,"kind":"click"}` |  |
| pick card 430 `{"card":430,"kind":"click"}` |  |

### Game 488 (recordings-1.45b/488.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick ST25-002 (deck) [PlayerTurn_Action]

the recording offers pick ST25-002 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -240 `{"card":-240,"kind":"click"}` |  |
| pick card -370 `{"card":-370,"kind":"click"}` |  |
| pick card -140 `{"card":-140,"kind":"click"}` |  |

### Game 489 (recordings-1.45b/489.json.gz)

Decision 76 (sim step 76), Options: options: only the recording has pick OP16-051 (deck) [PlayerTurn_Action]

the recording offers pick OP16-051 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 50 `{"card":50,"kind":"click"}` |  |
| pick card 280 `{"card":280,"kind":"click"}` |  |
| pick card 250 `{"card":250,"kind":"click"}` |  |

### Game 490 (recordings-1.45b/490.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-005 (deck) [PlayerTurn_Action]

the recording offers pick ST25-005 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -460 `{"card":-460,"kind":"click"}` |  |
| pick card -100 `{"card":-100,"kind":"click"}` |  |
| pick card -190 `{"card":-190,"kind":"click"}` |  |

### Game 491 (recordings-1.45b/491.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP06-058 (deck) [PlayerTurn_Action]

the recording offers pick OP06-058 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 240 `{"card":240,"kind":"click"}` |  |
| pick card 170 `{"card":170,"kind":"click"}` |  |
| pick card 490 `{"card":490,"kind":"click"}` |  |

### Game 492 (recordings-1.45b/492.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -440 `{"card":-440,"kind":"click"}` |  |
| pick card -160 `{"card":-160,"kind":"click"}` |  |
| pick card -10 `{"card":-10,"kind":"click"}` |  |

### Game 493 (recordings-1.45b/493.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP17-054 (deck) [PlayerTurn_Action]

the recording offers pick OP17-054 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -450 `{"card":-450,"kind":"click"}` |  |
| pick card -160 `{"card":-160,"kind":"click"}` |  |

### Game 494 (recordings-1.45b/494.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick ST25-003 (deck) [PlayerTurn_Action]

the recording offers pick ST25-003 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -110 `{"card":-110,"kind":"click"}` |  |
| pick card -250 `{"card":-250,"kind":"click"}` |  |
| pick card -360 `{"card":-360,"kind":"click"}` |  |

### Game 495 (recordings-1.45b/495.json.gz)

Decision 4 (sim step 4), Options: options: only the recording has pick EB05-028 (deck) [PlayerTurn_Action]

the recording offers pick EB05-028 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -490 `{"card":-490,"kind":"click"}` |  |
| pick card -260 `{"card":-260,"kind":"click"}` |  |

### Game 497 (recordings-1.45b/497.json.gz)

Decision 21 (sim step 21), Options: options: only the recording has pick ST33-004 (deck) [PlayerTurn_Action]

the recording offers pick ST33-004 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 100 `{"card":100,"kind":"click"}` |  |
| pick card 30 `{"card":30,"kind":"click"}` |  |
| pick card 290 `{"card":290,"kind":"click"}` |  |

### Game 498 (recordings-1.45b/498.json.gz)

Decision 157 (sim step 157), Options: options: only the recording has pick OP09-057 (deck) [PlayerTurn_Action]

the recording offers pick OP09-057 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card -140 `{"card":-140,"kind":"click"}` |  |
| pick card -270 `{"card":-270,"kind":"click"}` |  |
| pick card -470 `{"card":-470,"kind":"click"}` |  |

### Game 499 (recordings-1.45b/499.json.gz)

Decision 5 (sim step 5), Options: options: only the recording has pick OP09-056 (deck) [PlayerTurn_Action]

the recording offers pick OP09-056 (deck) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` | the FinalizeTopDeck button `{"button":"FinalizeTopDeck","choice":-1,"kind":"button"}` |
| pick card 210 `{"card":210,"kind":"click"}` |  |
| pick card 170 `{"card":170,"kind":"click"}` |  |
| pick card 40 `{"card":40,"kind":"click"}` |  |


## Known differences used

| Id | What | Kind | Status | Times used |
|---|---|---|---|---|
| D001 | Buggy's leader ability offered without 5 DON!! to pay for it | offered_not_allowed | provisional | 0 |
| D002 | Attack offered when the attacker has no target it can reach | offered_not_allowed | provisional | 0 |
| D003 | Ordering looked-at cards put back on the deck | bridge_doesnt_list | provisional | 0 |
| D004 | Life cards placed right after each player's own mulligan instead of after both | rule_fix | provisional | 500 |
| D005 | A player whose deck reaches 0 loses at the rule check after each move, not halfway through a step | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D006 | Both decks empty at once: the sim makes seat 0 lose, the rules make both players lose | rule_fix | provisional | 0 |
| D007 | Cancel offered while choosing an attack target | offered_not_allowed | provisional | 0 |
| D008 | The hit Life card is already in hand during the [Trigger] question | rule_fix | provisional | 23 |
| D009 | A Character counter always adds to the card being attacked | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D010 | A [Trigger] card is in the trash while its effect runs, instead of in no area | rule_fix | provisional | 26 |
| D011 | The order question lists effects that can't go first | offered_not_allowed | provisional | 0 |
| D012 | A [When Attacking] effect still resolves after its attacker left the field | rule_fix | provisional | 0 |
| D013 | The owner, not the resolving player, orders the Characters Gravity Blade puts on the deck bottom | rule_fix | provisional | 5 |
| D014 | A can't-attack lock ends at the end of the locked card's owner's turn | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D015 | The sim keeps the sick mark on cards that left the field | rule_fix | provisional | 3426 |
| D016 | A replacement offered that can't be carried out (Kyo with fewer than 2 cards in hand) | offered_not_allowed | provisional | 0 |
| D017 | The remover is the controller of the removing effect, including a step handed to the opponent | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D018 | A second replacement asked for a removal already replaced | offered_not_allowed | provisional | 1 |
| D019 | A battle's power boosts end before the [Trigger] question instead of at the end of the battle | rule_fix | provisional | 3 |
| D020 | A second replacement carried out for a removal already replaced | left_rules | provisional | 3 |
| D021 | A decision recorded after a player's deck has run out | picked_no_effect | provisional | 0 |
| D022 | The battle ends while a replacement for a [Trigger]'s removal still waits | rule_fix | provisional | 0 |
| D023 | A just-played Character stays marked sick until its owner's next turn starts, as in the sim | reading | provisional | excuses nothing (a reading for Zach to confirm) |
