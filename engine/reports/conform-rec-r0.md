# Replay test report conform-rec-r0

## Summary

We replayed 1000 games recorded from the sim through the Rust engine. At every decision the engine had to offer the same options and reach the same table as the recording.

- 596 played all the way through with every difference explained by an entry in `differences.md`.
- 404 of them stopped at a difference nothing explains: so one of the engine, the card data or a missing entry is wrong.
- 163278 of the 163617 decisions reached matched in full. 0 engine moves were found by searching and could not be compared with anything the sim recorded.
- Known differences were used 78216 times (the last section counts them by entry).

## Games

| Game | Decisions reached | Matched | Excused | Not compared | Result |
|---|---|---|---|---|---|
| 0 | 69 of 265 | 68 | 3 | 0 | failed: Options at decision 68 |
| 1 | 246 of 246 | 246 | 188 | 0 | ok |
| 2 | 258 of 258 | 258 | 191 | 0 | ok |
| 3 | 147 of 169 | 146 | 6 | 0 | failed: Options at decision 146 |
| 4 | 122 of 241 | 121 | 3 | 0 | failed: Options at decision 121 |
| 5 | 80 of 280 | 79 | 60 | 0 | failed: Options at decision 79 |
| 6 | 182 of 343 | 181 | 104 | 0 | failed: Table at decision 181 |
| 7 | 115 of 293 | 114 | 6 | 0 | failed: Options at decision 114 |
| 8 | 238 of 238 | 238 | 222 | 0 | ok |
| 9 | 170 of 175 | 169 | 149 | 0 | failed: Table at decision 169 |
| 10 | 107 of 107 | 107 | 28 | 0 | ok |
| 11 | 248 of 248 | 248 | 181 | 0 | ok |
| 12 | 217 of 217 | 217 | 152 | 0 | ok |
| 13 | 29 of 236 | 28 | 1 | 0 | failed: Table at decision 28 |
| 14 | 183 of 183 | 183 | 4 | 0 | ok |
| 15 | 127 of 243 | 126 | 39 | 0 | failed: Options at decision 126 |
| 16 | 84 of 239 | 83 | 4 | 0 | failed: Table at decision 83 |
| 17 | 249 of 249 | 249 | 196 | 0 | ok |
| 18 | 131 of 131 | 131 | 3 | 0 | ok |
| 19 | 120 of 299 | 120 | 37 | 0 | failed: Reveals at decision 119 |
| 20 | 171 of 305 | 170 | 160 | 0 | failed: Options at decision 170 |
| 21 | 137 of 137 | 137 | 26 | 0 | ok |
| 22 | 154 of 217 | 153 | 138 | 0 | failed: Table at decision 153 |
| 23 | 20 of 217 | 20 | 2 | 0 | failed: Reveals at decision 19 |
| 24 | 209 of 209 | 209 | 7 | 0 | ok |
| 25 | 211 of 225 | 210 | 129 | 0 | failed: Table at decision 210 |
| 26 | 196 of 196 | 196 | 177 | 0 | ok |
| 27 | 221 of 221 | 221 | 213 | 0 | ok |
| 28 | 218 of 218 | 218 | 204 | 0 | ok |
| 29 | 174 of 174 | 174 | 7 | 0 | ok |
| 30 | 45 of 114 | 45 | 2 | 0 | failed: Reveals at decision 44 |
| 31 | 203 of 203 | 203 | 183 | 0 | ok |
| 32 | 245 of 393 | 245 | 220 | 0 | failed: Reveals at decision 244 |
| 33 | 156 of 156 | 156 | 10 | 0 | ok |
| 34 | 136 of 136 | 136 | 23 | 0 | ok |
| 35 | 262 of 262 | 262 | 93 | 0 | ok |
| 36 | 282 of 282 | 282 | 243 | 0 | ok |
| 37 | 218 of 218 | 218 | 124 | 0 | ok |
| 38 | 256 of 256 | 256 | 204 | 0 | ok |
| 39 | 167 of 167 | 167 | 132 | 0 | ok |
| 40 | 156 of 244 | 155 | 131 | 0 | failed: Options at decision 155 |
| 41 | 22 of 215 | 21 | 2 | 0 | failed: Options at decision 21 |
| 42 | 192 of 192 | 192 | 24 | 0 | ok |
| 43 | 90 of 308 | 89 | 20 | 0 | failed: Options at decision 89 |
| 44 | 185 of 185 | 185 | 131 | 0 | ok |
| 45 | 177 of 177 | 177 | 18 | 0 | ok |
| 46 | 45 of 149 | 44 | 4 | 0 | failed: Table at decision 44 |
| 47 | 238 of 238 | 238 | 195 | 0 | ok |
| 48 | 263 of 263 | 263 | 92 | 0 | ok |
| 49 | 106 of 345 | 106 | 35 | 0 | failed: Reveals at decision 105 |
| 50 | 224 of 224 | 224 | 140 | 0 | ok |
| 51 | 233 of 239 | 232 | 222 | 0 | failed: Options at decision 232 |
| 52 | 59 of 198 | 58 | 45 | 0 | failed: Table at decision 58 |
| 53 | 38 of 251 | 37 | 2 | 0 | failed: Table at decision 37 |
| 54 | 127 of 236 | 126 | 5 | 0 | failed: Options at decision 126 |
| 55 | 224 of 304 | 223 | 191 | 0 | failed: Options at decision 223 |
| 56 | 58 of 260 | 57 | 11 | 0 | failed: Options at decision 57 |
| 57 | 78 of 133 | 77 | 23 | 0 | failed: Table at decision 77 |
| 58 | 152 of 152 | 152 | 97 | 0 | ok |
| 59 | 154 of 259 | 153 | 103 | 0 | failed: Table at decision 153 |
| 60 | 204 of 204 | 204 | 182 | 0 | ok |
| 61 | 134 of 145 | 133 | 73 | 0 | failed: Table at decision 133 |
| 62 | 225 of 225 | 225 | 123 | 0 | ok |
| 63 | 70 of 231 | 69 | 56 | 0 | failed: Options at decision 69 |
| 64 | 47 of 313 | 46 | 2 | 0 | failed: Table at decision 46 |
| 65 | 258 of 258 | 258 | 236 | 0 | ok |
| 66 | 138 of 190 | 137 | 99 | 0 | failed: Table at decision 137 |
| 67 | 86 of 376 | 85 | 71 | 0 | failed: Table at decision 85 |
| 68 | 282 of 282 | 282 | 279 | 0 | ok |
| 69 | 160 of 181 | 159 | 3 | 0 | failed: Table at decision 159 |
| 70 | 175 of 175 | 175 | 128 | 0 | ok |
| 71 | 209 of 209 | 209 | 166 | 0 | ok |
| 72 | 101 of 178 | 100 | 80 | 0 | failed: Table at decision 100 |
| 73 | 215 of 215 | 215 | 10 | 0 | ok |
| 74 | 137 of 137 | 137 | 59 | 0 | ok |
| 75 | 253 of 253 | 253 | 152 | 0 | ok |
| 76 | 246 of 246 | 246 | 180 | 0 | ok |
| 77 | 261 of 261 | 261 | 170 | 0 | ok |
| 78 | 139 of 139 | 139 | 67 | 0 | ok |
| 79 | 259 of 259 | 259 | 132 | 0 | ok |
| 80 | 153 of 153 | 153 | 126 | 0 | ok |
| 81 | 245 of 245 | 245 | 220 | 0 | ok |
| 82 | 96 of 264 | 95 | 4 | 0 | failed: Options at decision 95 |
| 83 | 236 of 236 | 236 | 7 | 0 | ok |
| 84 | 82 of 146 | 81 | 34 | 0 | failed: Table at decision 81 |
| 85 | 255 of 255 | 255 | 243 | 0 | ok |
| 86 | 206 of 317 | 205 | 140 | 0 | failed: Table at decision 205 |
| 87 | 63 of 201 | 63 | 41 | 0 | failed: Reveals at decision 62 |
| 88 | 219 of 393 | 218 | 152 | 0 | failed: Gap at decision 218 |
| 89 | 43 of 308 | 43 | 21 | 0 | failed: Reveals at decision 42 |
| 90 | 227 of 227 | 227 | 4 | 0 | ok |
| 91 | 102 of 175 | 101 | 35 | 0 | failed: Options at decision 101 |
| 92 | 84 of 186 | 83 | 33 | 0 | failed: Options at decision 83 |
| 93 | 152 of 152 | 152 | 91 | 0 | ok |
| 94 | 177 of 246 | 176 | 144 | 0 | failed: Options at decision 176 |
| 95 | 134 of 134 | 134 | 3 | 0 | ok |
| 96 | 122 of 192 | 121 | 6 | 0 | failed: Options at decision 121 |
| 97 | 239 of 239 | 239 | 168 | 0 | ok |
| 98 | 126 of 169 | 125 | 4 | 0 | failed: Table at decision 125 |
| 99 | 176 of 304 | 175 | 59 | 0 | failed: Options at decision 175 |
| 100 | 76 of 302 | 75 | 40 | 0 | failed: Options at decision 75 |
| 101 | 214 of 214 | 214 | 91 | 0 | ok |
| 102 | 238 of 238 | 238 | 158 | 0 | ok |
| 103 | 82 of 82 | 82 | 6 | 0 | ok |
| 104 | 205 of 205 | 205 | 198 | 0 | ok |
| 105 | 120 of 206 | 119 | 50 | 0 | failed: Table at decision 119 |
| 106 | 264 of 264 | 264 | 127 | 0 | ok |
| 107 | 249 of 256 | 248 | 211 | 0 | failed: Options at decision 248 |
| 108 | 67 of 176 | 66 | 2 | 0 | failed: Options at decision 66 |
| 109 | 133 of 133 | 133 | 2 | 0 | ok |
| 110 | 128 of 145 | 127 | 49 | 0 | failed: Options at decision 127 |
| 111 | 197 of 270 | 197 | 101 | 0 | failed: Reveals at decision 196 |
| 112 | 228 of 228 | 228 | 164 | 0 | ok |
| 113 | 124 of 124 | 124 | 59 | 0 | ok |
| 114 | 85 of 185 | 84 | 53 | 0 | failed: Table at decision 84 |
| 115 | 223 of 223 | 223 | 86 | 0 | ok |
| 116 | 178 of 178 | 178 | 153 | 0 | ok |
| 117 | 62 of 171 | 61 | 1 | 0 | failed: Options at decision 61 |
| 118 | 99 of 173 | 98 | 13 | 0 | failed: Table at decision 98 |
| 119 | 176 of 345 | 175 | 106 | 0 | failed: Table at decision 175 |
| 120 | 123 of 123 | 123 | 74 | 0 | ok |
| 121 | 193 of 203 | 192 | 113 | 0 | failed: Options at decision 192 |
| 122 | 160 of 234 | 159 | 123 | 0 | failed: Table at decision 159 |
| 123 | 126 of 195 | 125 | 115 | 0 | failed: Options at decision 125 |
| 124 | 205 of 205 | 205 | 91 | 0 | ok |
| 125 | 159 of 159 | 159 | 23 | 0 | ok |
| 126 | 174 of 174 | 174 | 145 | 0 | ok |
| 127 | 222 of 222 | 222 | 153 | 0 | ok |
| 128 | 76 of 234 | 75 | 3 | 0 | failed: Options at decision 75 |
| 129 | 186 of 186 | 186 | 184 | 0 | ok |
| 130 | 24 of 241 | 23 | 2 | 0 | failed: Options at decision 23 |
| 131 | 205 of 205 | 205 | 105 | 0 | ok |
| 132 | 131 of 269 | 131 | 13 | 0 | failed: Reveals at decision 130 |
| 133 | 113 of 113 | 113 | 29 | 0 | ok |
| 134 | 155 of 155 | 155 | 30 | 0 | ok |
| 135 | 143 of 143 | 143 | 71 | 0 | ok |
| 136 | 225 of 225 | 225 | 100 | 0 | ok |
| 137 | 23 of 154 | 23 | 3 | 0 | failed: Reveals at decision 22 |
| 138 | 121 of 121 | 121 | 7 | 0 | ok |
| 139 | 112 of 233 | 111 | 93 | 0 | failed: Options at decision 111 |
| 140 | 80 of 321 | 80 | 57 | 0 | failed: Reveals at decision 79 |
| 141 | 50 of 171 | 49 | 33 | 0 | failed: Table at decision 49 |
| 142 | 94 of 230 | 93 | 40 | 0 | failed: Table at decision 93 |
| 143 | 81 of 208 | 80 | 2 | 0 | failed: Table at decision 80 |
| 144 | 124 of 124 | 124 | 6 | 0 | ok |
| 145 | 152 of 152 | 152 | 69 | 0 | ok |
| 146 | 219 of 219 | 219 | 136 | 0 | ok |
| 147 | 30 of 135 | 30 | 6 | 0 | failed: Reveals at decision 29 |
| 148 | 136 of 136 | 136 | 102 | 0 | ok |
| 149 | 208 of 329 | 208 | 193 | 0 | failed: Reveals at decision 207 |
| 150 | 198 of 198 | 198 | 152 | 0 | ok |
| 151 | 220 of 220 | 220 | 207 | 0 | ok |
| 152 | 181 of 229 | 180 | 159 | 0 | failed: Table at decision 180 |
| 153 | 229 of 229 | 229 | 81 | 0 | ok |
| 154 | 257 of 257 | 257 | 192 | 0 | ok |
| 155 | 315 of 315 | 315 | 274 | 0 | ok |
| 156 | 82 of 172 | 82 | 23 | 0 | failed: Reveals at decision 81 |
| 157 | 199 of 199 | 199 | 86 | 0 | ok |
| 158 | 94 of 116 | 93 | 1 | 0 | failed: Options at decision 93 |
| 159 | 298 of 298 | 298 | 268 | 0 | ok |
| 160 | 184 of 184 | 184 | 123 | 0 | ok |
| 161 | 278 of 278 | 278 | 193 | 0 | ok |
| 162 | 83 of 348 | 83 | 3 | 0 | failed: Reveals at decision 82 |
| 163 | 112 of 112 | 112 | 43 | 0 | ok |
| 164 | 298 of 338 | 297 | 251 | 0 | failed: Table at decision 297 |
| 165 | 182 of 182 | 182 | 142 | 0 | ok |
| 166 | 192 of 192 | 192 | 175 | 0 | ok |
| 167 | 61 of 254 | 60 | 1 | 0 | failed: Table at decision 60 |
| 168 | 290 of 290 | 290 | 178 | 0 | ok |
| 169 | 147 of 147 | 147 | 117 | 0 | ok |
| 170 | 159 of 159 | 159 | 97 | 0 | ok |
| 171 | 195 of 195 | 195 | 122 | 0 | ok |
| 172 | 180 of 180 | 180 | 67 | 0 | ok |
| 173 | 107 of 239 | 107 | 14 | 0 | failed: Reveals at decision 106 |
| 174 | 84 of 173 | 84 | 45 | 0 | failed: Reveals at decision 83 |
| 175 | 232 of 232 | 232 | 158 | 0 | ok |
| 176 | 266 of 266 | 266 | 243 | 0 | ok |
| 177 | 144 of 144 | 144 | 75 | 0 | ok |
| 178 | 103 of 103 | 103 | 4 | 0 | ok |
| 179 | 269 of 269 | 269 | 217 | 0 | ok |
| 180 | 164 of 171 | 163 | 118 | 0 | failed: Table at decision 163 |
| 181 | 72 of 232 | 71 | 18 | 0 | failed: Table at decision 71 |
| 182 | 207 of 207 | 207 | 30 | 0 | ok |
| 183 | 175 of 175 | 175 | 132 | 0 | ok |
| 184 | 237 of 237 | 237 | 137 | 0 | ok |
| 185 | 199 of 199 | 199 | 159 | 0 | ok |
| 186 | 248 of 248 | 248 | 229 | 0 | ok |
| 187 | 49 of 105 | 48 | 28 | 0 | failed: Table at decision 48 |
| 188 | 213 of 213 | 213 | 169 | 0 | ok |
| 189 | 47 of 216 | 46 | 7 | 0 | failed: Table at decision 46 |
| 190 | 244 of 304 | 243 | 230 | 0 | failed: Table at decision 243 |
| 191 | 199 of 199 | 199 | 124 | 0 | ok |
| 192 | 118 of 118 | 118 | 39 | 0 | ok |
| 193 | 93 of 93 | 93 | 76 | 0 | ok |
| 194 | 111 of 215 | 110 | 84 | 0 | failed: Table at decision 110 |
| 195 | 254 of 299 | 253 | 225 | 0 | failed: Table at decision 253 |
| 196 | 192 of 192 | 192 | 142 | 0 | ok |
| 197 | 105 of 197 | 104 | 6 | 0 | failed: Table at decision 104 |
| 198 | 191 of 191 | 191 | 165 | 0 | ok |
| 199 | 158 of 158 | 158 | 46 | 0 | ok |
| 200 | 246 of 246 | 244 | 221 | 0 | ok |
| 201 | 155 of 155 | 155 | 67 | 0 | ok |
| 202 | 97 of 97 | 97 | 3 | 0 | ok |
| 203 | 47 of 135 | 46 | 4 | 0 | failed: Options at decision 46 |
| 204 | 87 of 87 | 87 | 5 | 0 | ok |
| 205 | 110 of 145 | 109 | 14 | 0 | failed: Options at decision 109 |
| 206 | 184 of 184 | 184 | 181 | 0 | ok |
| 207 | 280 of 358 | 279 | 242 | 0 | failed: Table at decision 279 |
| 208 | 196 of 196 | 196 | 142 | 0 | ok |
| 209 | 180 of 180 | 180 | 129 | 0 | ok |
| 210 | 259 of 259 | 259 | 7 | 0 | ok |
| 211 | 88 of 88 | 88 | 25 | 0 | ok |
| 212 | 260 of 309 | 259 | 237 | 0 | failed: Table at decision 259 |
| 213 | 275 of 275 | 275 | 10 | 0 | ok |
| 214 | 256 of 256 | 256 | 91 | 0 | ok |
| 215 | 75 of 238 | 74 | 17 | 0 | failed: Options at decision 74 |
| 216 | 168 of 168 | 168 | 102 | 0 | ok |
| 217 | 145 of 145 | 145 | 133 | 0 | ok |
| 218 | 181 of 181 | 181 | 132 | 0 | ok |
| 219 | 67 of 321 | 66 | 2 | 0 | failed: Table at decision 66 |
| 220 | 71 of 211 | 70 | 15 | 0 | failed: Options at decision 70 |
| 221 | 93 of 164 | 92 | 72 | 0 | failed: Table at decision 92 |
| 222 | 137 of 137 | 137 | 107 | 0 | ok |
| 223 | 204 of 204 | 204 | 5 | 0 | ok |
| 224 | 261 of 261 | 261 | 170 | 0 | ok |
| 225 | 135 of 135 | 135 | 5 | 0 | ok |
| 226 | 207 of 207 | 207 | 8 | 0 | ok |
| 227 | 234 of 234 | 234 | 128 | 0 | ok |
| 228 | 179 of 179 | 179 | 57 | 0 | ok |
| 229 | 173 of 214 | 172 | 164 | 0 | failed: Options at decision 172 |
| 230 | 206 of 206 | 206 | 154 | 0 | ok |
| 231 | 237 of 237 | 237 | 185 | 0 | ok |
| 232 | 169 of 169 | 169 | 83 | 0 | ok |
| 233 | 196 of 196 | 196 | 44 | 0 | ok |
| 234 | 89 of 89 | 89 | 22 | 0 | ok |
| 235 | 56 of 324 | 55 | 8 | 0 | failed: Options at decision 55 |
| 236 | 70 of 221 | 69 | 3 | 0 | failed: Table at decision 69 |
| 237 | 102 of 102 | 102 | 52 | 0 | ok |
| 238 | 301 of 306 | 300 | 233 | 0 | failed: Options at decision 300 |
| 239 | 138 of 236 | 137 | 91 | 0 | failed: Options at decision 137 |
| 240 | 199 of 248 | 198 | 66 | 0 | failed: Table at decision 198 |
| 241 | 84 of 199 | 83 | 71 | 0 | failed: Options at decision 83 |
| 242 | 203 of 203 | 203 | 147 | 0 | ok |
| 243 | 247 of 247 | 247 | 148 | 0 | ok |
| 244 | 86 of 192 | 85 | 42 | 0 | failed: Table at decision 85 |
| 245 | 181 of 181 | 181 | 103 | 0 | ok |
| 246 | 118 of 118 | 118 | 58 | 0 | ok |
| 247 | 38 of 124 | 37 | 3 | 0 | failed: Table at decision 37 |
| 248 | 352 of 352 | 352 | 338 | 0 | ok |
| 249 | 286 of 286 | 286 | 232 | 0 | ok |
| 250 | 102 of 221 | 102 | 7 | 0 | failed: Reveals at decision 101 |
| 251 | 117 of 174 | 116 | 79 | 0 | failed: Table at decision 116 |
| 252 | 77 of 77 | 77 | 50 | 0 | ok |
| 253 | 217 of 217 | 217 | 198 | 0 | ok |
| 254 | 180 of 180 | 180 | 128 | 0 | ok |
| 255 | 93 of 215 | 92 | 5 | 0 | failed: Table at decision 92 |
| 256 | 146 of 188 | 145 | 102 | 0 | failed: Table at decision 145 |
| 257 | 165 of 165 | 165 | 36 | 0 | ok |
| 258 | 174 of 174 | 174 | 143 | 0 | ok |
| 259 | 119 of 190 | 118 | 66 | 0 | failed: Options at decision 118 |
| 260 | 125 of 125 | 125 | 49 | 0 | ok |
| 261 | 149 of 149 | 149 | 76 | 0 | ok |
| 262 | 152 of 180 | 151 | 11 | 0 | failed: Table at decision 151 |
| 263 | 80 of 250 | 79 | 1 | 0 | failed: Options at decision 79 |
| 264 | 282 of 297 | 281 | 249 | 0 | failed: Table at decision 281 |
| 265 | 102 of 157 | 101 | 6 | 0 | failed: Table at decision 101 |
| 266 | 215 of 215 | 215 | 201 | 0 | ok |
| 267 | 317 of 317 | 317 | 291 | 0 | ok |
| 268 | 186 of 199 | 185 | 63 | 0 | failed: Table at decision 185 |
| 269 | 77 of 294 | 76 | 33 | 0 | failed: Table at decision 76 |
| 270 | 127 of 127 | 127 | 53 | 0 | ok |
| 271 | 114 of 135 | 113 | 69 | 0 | failed: Table at decision 113 |
| 272 | 221 of 226 | 220 | 64 | 0 | failed: Options at decision 220 |
| 273 | 75 of 132 | 74 | 37 | 0 | failed: Options at decision 74 |
| 274 | 171 of 171 | 171 | 125 | 0 | ok |
| 275 | 151 of 161 | 150 | 58 | 0 | failed: Table at decision 150 |
| 276 | 183 of 183 | 183 | 156 | 0 | ok |
| 277 | 215 of 215 | 215 | 158 | 0 | ok |
| 278 | 60 of 313 | 60 | 53 | 0 | failed: Reveals at decision 59 |
| 279 | 205 of 288 | 204 | 197 | 0 | failed: Table at decision 204 |
| 280 | 190 of 190 | 190 | 127 | 0 | ok |
| 281 | 210 of 257 | 209 | 183 | 0 | failed: Table at decision 209 |
| 282 | 119 of 160 | 118 | 7 | 0 | failed: Table at decision 118 |
| 283 | 179 of 202 | 178 | 122 | 0 | failed: Gap at decision 178 |
| 284 | 179 of 179 | 179 | 120 | 0 | ok |
| 285 | 170 of 170 | 170 | 85 | 0 | ok |
| 286 | 128 of 128 | 128 | 91 | 0 | ok |
| 287 | 69 of 145 | 68 | 3 | 0 | failed: Table at decision 68 |
| 288 | 143 of 158 | 142 | 94 | 0 | failed: Options at decision 142 |
| 289 | 172 of 172 | 172 | 12 | 0 | ok |
| 290 | 161 of 161 | 161 | 143 | 0 | ok |
| 291 | 148 of 200 | 147 | 64 | 0 | failed: Options at decision 147 |
| 292 | 232 of 232 | 232 | 5 | 0 | ok |
| 293 | 234 of 234 | 234 | 202 | 0 | ok |
| 294 | 161 of 202 | 160 | 85 | 0 | failed: Gap at decision 160 |
| 295 | 243 of 253 | 242 | 216 | 0 | failed: Table at decision 242 |
| 296 | 283 of 303 | 282 | 226 | 0 | failed: Table at decision 282 |
| 297 | 208 of 208 | 208 | 187 | 0 | ok |
| 298 | 259 of 259 | 259 | 194 | 0 | ok |
| 299 | 239 of 239 | 239 | 197 | 0 | ok |
| 300 | 272 of 272 | 272 | 154 | 0 | ok |
| 301 | 144 of 144 | 144 | 117 | 0 | ok |
| 302 | 113 of 113 | 113 | 25 | 0 | ok |
| 303 | 298 of 298 | 298 | 221 | 0 | ok |
| 304 | 139 of 139 | 139 | 111 | 0 | ok |
| 305 | 213 of 213 | 213 | 102 | 0 | ok |
| 306 | 273 of 273 | 273 | 162 | 0 | ok |
| 307 | 256 of 256 | 256 | 209 | 0 | ok |
| 308 | 240 of 283 | 239 | 210 | 0 | failed: Table at decision 239 |
| 309 | 205 of 205 | 205 | 179 | 0 | ok |
| 310 | 136 of 227 | 135 | 19 | 0 | failed: Options at decision 135 |
| 311 | 99 of 337 | 98 | 3 | 0 | failed: Table at decision 98 |
| 312 | 140 of 190 | 139 | 104 | 0 | failed: Table at decision 139 |
| 313 | 125 of 125 | 125 | 33 | 0 | ok |
| 314 | 124 of 280 | 123 | 100 | 0 | failed: Options at decision 123 |
| 315 | 133 of 179 | 132 | 20 | 0 | failed: Table at decision 132 |
| 316 | 119 of 249 | 118 | 83 | 0 | failed: Table at decision 118 |
| 317 | 84 of 156 | 83 | 67 | 0 | failed: Options at decision 83 |
| 318 | 117 of 117 | 117 | 105 | 0 | ok |
| 319 | 111 of 111 | 111 | 26 | 0 | ok |
| 320 | 329 of 329 | 329 | 281 | 0 | ok |
| 321 | 155 of 289 | 154 | 142 | 0 | failed: Options at decision 154 |
| 322 | 74 of 159 | 73 | 65 | 0 | failed: Options at decision 73 |
| 323 | 198 of 198 | 198 | 47 | 0 | ok |
| 324 | 281 of 281 | 281 | 202 | 0 | ok |
| 325 | 175 of 175 | 175 | 138 | 0 | ok |
| 326 | 196 of 196 | 196 | 97 | 0 | ok |
| 327 | 148 of 202 | 147 | 111 | 0 | failed: Options at decision 147 |
| 328 | 113 of 113 | 113 | 85 | 0 | ok |
| 329 | 115 of 195 | 114 | 97 | 0 | failed: Table at decision 114 |
| 330 | 170 of 170 | 170 | 59 | 0 | ok |
| 331 | 125 of 249 | 125 | 86 | 0 | failed: Reveals at decision 124 |
| 332 | 190 of 258 | 189 | 174 | 0 | failed: Table at decision 189 |
| 333 | 184 of 184 | 184 | 170 | 0 | ok |
| 334 | 228 of 249 | 227 | 164 | 0 | failed: Table at decision 227 |
| 335 | 135 of 135 | 135 | 43 | 0 | ok |
| 336 | 58 of 263 | 57 | 3 | 0 | failed: Table at decision 57 |
| 337 | 116 of 252 | 115 | 92 | 0 | failed: Table at decision 115 |
| 338 | 33 of 264 | 32 | 2 | 0 | failed: Options at decision 32 |
| 339 | 181 of 181 | 181 | 96 | 0 | ok |
| 340 | 200 of 200 | 200 | 186 | 0 | ok |
| 341 | 107 of 216 | 107 | 14 | 0 | failed: Reveals at decision 106 |
| 342 | 285 of 285 | 285 | 92 | 0 | ok |
| 343 | 145 of 145 | 145 | 131 | 0 | ok |
| 344 | 185 of 185 | 185 | 139 | 0 | ok |
| 345 | 94 of 251 | 93 | 3 | 0 | failed: Options at decision 93 |
| 346 | 130 of 130 | 130 | 107 | 0 | ok |
| 347 | 198 of 198 | 198 | 100 | 0 | ok |
| 348 | 182 of 182 | 182 | 9 | 0 | ok |
| 349 | 147 of 147 | 147 | 18 | 0 | ok |
| 350 | 331 of 331 | 331 | 270 | 0 | ok |
| 351 | 65 of 158 | 64 | 25 | 0 | failed: Table at decision 64 |
| 352 | 128 of 180 | 127 | 55 | 0 | failed: Options at decision 127 |
| 353 | 88 of 88 | 88 | 77 | 0 | ok |
| 354 | 189 of 196 | 188 | 179 | 0 | failed: Options at decision 188 |
| 355 | 198 of 198 | 198 | 147 | 0 | ok |
| 356 | 66 of 239 | 65 | 13 | 0 | failed: Table at decision 65 |
| 357 | 36 of 156 | 35 | 2 | 0 | failed: Options at decision 35 |
| 358 | 64 of 138 | 63 | 3 | 0 | failed: Options at decision 63 |
| 359 | 213 of 213 | 213 | 157 | 0 | ok |
| 360 | 124 of 124 | 124 | 106 | 0 | ok |
| 361 | 166 of 166 | 166 | 127 | 0 | ok |
| 362 | 150 of 205 | 149 | 90 | 0 | failed: Gap at decision 149 |
| 363 | 149 of 149 | 149 | 4 | 0 | ok |
| 364 | 162 of 162 | 162 | 89 | 0 | ok |
| 365 | 172 of 172 | 172 | 20 | 0 | ok |
| 366 | 128 of 235 | 127 | 10 | 0 | failed: Table at decision 127 |
| 367 | 85 of 130 | 84 | 49 | 0 | failed: Options at decision 84 |
| 368 | 155 of 155 | 155 | 88 | 0 | ok |
| 369 | 136 of 215 | 135 | 40 | 0 | failed: Table at decision 135 |
| 370 | 241 of 241 | 241 | 228 | 0 | ok |
| 371 | 179 of 285 | 179 | 74 | 0 | failed: Reveals at decision 178 |
| 372 | 92 of 217 | 91 | 30 | 0 | failed: Table at decision 91 |
| 373 | 74 of 74 | 74 | 1 | 0 | ok |
| 374 | 67 of 277 | 66 | 51 | 0 | failed: Options at decision 66 |
| 375 | 115 of 115 | 115 | 23 | 0 | ok |
| 376 | 200 of 228 | 199 | 137 | 0 | failed: Options at decision 199 |
| 377 | 244 of 244 | 244 | 91 | 0 | ok |
| 378 | 138 of 138 | 138 | 114 | 0 | ok |
| 379 | 306 of 310 | 305 | 192 | 0 | failed: Table at decision 305 |
| 380 | 220 of 220 | 220 | 152 | 0 | ok |
| 381 | 207 of 207 | 207 | 161 | 0 | ok |
| 382 | 93 of 259 | 92 | 88 | 0 | failed: Options at decision 92 |
| 383 | 80 of 299 | 79 | 33 | 0 | failed: Options at decision 79 |
| 384 | 103 of 282 | 102 | 40 | 0 | failed: Table at decision 102 |
| 385 | 162 of 162 | 162 | 134 | 0 | ok |
| 386 | 89 of 233 | 89 | 19 | 0 | failed: Reveals at decision 88 |
| 387 | 143 of 143 | 143 | 13 | 0 | ok |
| 388 | 307 of 314 | 306 | 215 | 0 | failed: Table at decision 306 |
| 389 | 328 of 328 | 328 | 316 | 0 | ok |
| 390 | 159 of 159 | 159 | 152 | 0 | ok |
| 391 | 150 of 150 | 150 | 77 | 0 | ok |
| 392 | 339 of 344 | 338 | 300 | 0 | failed: Table at decision 338 |
| 393 | 204 of 247 | 203 | 94 | 0 | failed: Table at decision 203 |
| 394 | 223 of 223 | 223 | 189 | 0 | ok |
| 395 | 221 of 221 | 221 | 174 | 0 | ok |
| 396 | 311 of 311 | 311 | 246 | 0 | ok |
| 397 | 187 of 187 | 187 | 75 | 0 | ok |
| 398 | 167 of 260 | 166 | 146 | 0 | failed: Table at decision 166 |
| 399 | 74 of 164 | 73 | 4 | 0 | failed: Options at decision 73 |
| 400 | 295 of 295 | 295 | 162 | 0 | ok |
| 401 | 132 of 132 | 132 | 4 | 0 | ok |
| 402 | 119 of 258 | 118 | 4 | 0 | failed: Table at decision 118 |
| 403 | 77 of 228 | 76 | 2 | 0 | failed: Options at decision 76 |
| 404 | 238 of 291 | 237 | 185 | 0 | failed: Table at decision 237 |
| 405 | 149 of 149 | 149 | 30 | 0 | ok |
| 406 | 173 of 173 | 173 | 78 | 0 | ok |
| 407 | 86 of 188 | 85 | 2 | 0 | failed: Options at decision 85 |
| 408 | 100 of 209 | 99 | 74 | 0 | failed: Options at decision 99 |
| 409 | 171 of 171 | 171 | 61 | 0 | ok |
| 410 | 28 of 205 | 28 | 4 | 0 | failed: Reveals at decision 27 |
| 411 | 99 of 213 | 98 | 26 | 0 | failed: Options at decision 98 |
| 412 | 83 of 265 | 83 | 11 | 0 | failed: Reveals at decision 82 |
| 413 | 180 of 180 | 180 | 62 | 0 | ok |
| 414 | 188 of 188 | 188 | 104 | 0 | ok |
| 415 | 71 of 183 | 70 | 1 | 0 | failed: Table at decision 70 |
| 416 | 107 of 204 | 107 | 50 | 0 | failed: Reveals at decision 106 |
| 417 | 276 of 276 | 276 | 192 | 0 | ok |
| 418 | 197 of 256 | 196 | 5 | 0 | failed: Table at decision 196 |
| 419 | 109 of 109 | 109 | 81 | 0 | ok |
| 420 | 173 of 274 | 172 | 43 | 0 | failed: Table at decision 172 |
| 421 | 250 of 250 | 250 | 167 | 0 | ok |
| 422 | 161 of 161 | 161 | 96 | 0 | ok |
| 423 | 151 of 151 | 151 | 136 | 0 | ok |
| 424 | 131 of 346 | 130 | 54 | 0 | failed: Options at decision 130 |
| 425 | 171 of 171 | 171 | 160 | 0 | ok |
| 426 | 239 of 239 | 239 | 164 | 0 | ok |
| 427 | 72 of 318 | 72 | 67 | 0 | failed: Reveals at decision 71 |
| 428 | 163 of 163 | 163 | 10 | 0 | ok |
| 429 | 94 of 171 | 93 | 17 | 0 | failed: Table at decision 93 |
| 430 | 99 of 99 | 99 | 43 | 0 | ok |
| 431 | 227 of 227 | 227 | 189 | 0 | ok |
| 432 | 46 of 274 | 46 | 2 | 0 | failed: Reveals at decision 45 |
| 433 | 351 of 359 | 350 | 342 | 0 | failed: Table at decision 350 |
| 434 | 113 of 134 | 112 | 76 | 0 | failed: Table at decision 112 |
| 435 | 147 of 154 | 146 | 111 | 0 | failed: Options at decision 146 |
| 436 | 61 of 263 | 60 | 2 | 0 | failed: Options at decision 60 |
| 437 | 81 of 178 | 81 | 6 | 0 | failed: Reveals at decision 80 |
| 438 | 166 of 166 | 166 | 155 | 0 | ok |
| 439 | 212 of 212 | 212 | 183 | 0 | ok |
| 440 | 181 of 248 | 181 | 142 | 0 | failed: Reveals at decision 180 |
| 441 | 276 of 361 | 275 | 236 | 0 | failed: Table at decision 275 |
| 442 | 250 of 276 | 249 | 121 | 0 | failed: Gap at decision 249 |
| 443 | 282 of 282 | 282 | 234 | 0 | ok |
| 444 | 243 of 243 | 243 | 8 | 0 | ok |
| 445 | 152 of 152 | 152 | 58 | 0 | ok |
| 446 | 134 of 318 | 133 | 94 | 0 | failed: Options at decision 133 |
| 447 | 235 of 235 | 235 | 176 | 0 | ok |
| 448 | 323 of 323 | 323 | 225 | 0 | ok |
| 449 | 324 of 324 | 324 | 307 | 0 | ok |
| 450 | 64 of 220 | 63 | 3 | 0 | failed: Options at decision 63 |
| 451 | 202 of 202 | 202 | 183 | 0 | ok |
| 452 | 266 of 278 | 265 | 240 | 0 | failed: Table at decision 265 |
| 453 | 215 of 215 | 215 | 23 | 0 | ok |
| 454 | 125 of 125 | 125 | 58 | 0 | ok |
| 455 | 207 of 207 | 207 | 189 | 0 | ok |
| 456 | 218 of 330 | 217 | 195 | 0 | failed: Table at decision 217 |
| 457 | 134 of 134 | 134 | 11 | 0 | ok |
| 458 | 143 of 143 | 143 | 132 | 0 | ok |
| 459 | 133 of 133 | 133 | 62 | 0 | ok |
| 460 | 184 of 184 | 184 | 44 | 0 | ok |
| 461 | 209 of 209 | 209 | 111 | 0 | ok |
| 462 | 226 of 226 | 226 | 165 | 0 | ok |
| 463 | 94 of 94 | 94 | 8 | 0 | ok |
| 464 | 93 of 93 | 93 | 3 | 0 | ok |
| 465 | 91 of 187 | 90 | 70 | 0 | failed: Table at decision 90 |
| 466 | 165 of 287 | 164 | 94 | 0 | failed: Options at decision 164 |
| 467 | 201 of 201 | 201 | 38 | 0 | ok |
| 468 | 93 of 293 | 92 | 56 | 0 | failed: Table at decision 92 |
| 469 | 114 of 197 | 114 | 106 | 0 | failed: Reveals at decision 113 |
| 470 | 134 of 238 | 133 | 118 | 0 | failed: Options at decision 133 |
| 471 | 230 of 306 | 230 | 129 | 0 | failed: Reveals at decision 229 |
| 472 | 91 of 307 | 90 | 70 | 0 | failed: Options at decision 90 |
| 473 | 144 of 144 | 144 | 65 | 0 | ok |
| 474 | 110 of 157 | 109 | 86 | 0 | failed: Table at decision 109 |
| 475 | 173 of 173 | 173 | 139 | 0 | ok |
| 476 | 197 of 197 | 197 | 4 | 0 | ok |
| 477 | 36 of 150 | 35 | 1 | 0 | failed: Table at decision 35 |
| 478 | 106 of 116 | 105 | 26 | 0 | failed: Table at decision 105 |
| 479 | 270 of 270 | 270 | 128 | 0 | ok |
| 480 | 149 of 149 | 149 | 105 | 0 | ok |
| 481 | 326 of 326 | 326 | 214 | 0 | ok |
| 482 | 129 of 208 | 129 | 33 | 0 | failed: Reveals at decision 128 |
| 483 | 217 of 217 | 217 | 201 | 0 | ok |
| 484 | 267 of 287 | 266 | 169 | 0 | failed: Table at decision 266 |
| 485 | 171 of 171 | 171 | 123 | 0 | ok |
| 486 | 190 of 190 | 190 | 186 | 0 | ok |
| 487 | 189 of 276 | 188 | 167 | 0 | failed: Options at decision 188 |
| 488 | 283 of 283 | 283 | 208 | 0 | ok |
| 489 | 189 of 189 | 189 | 95 | 0 | ok |
| 490 | 121 of 121 | 121 | 90 | 0 | ok |
| 491 | 124 of 145 | 123 | 86 | 0 | failed: Table at decision 123 |
| 492 | 141 of 141 | 141 | 116 | 0 | ok |
| 493 | 79 of 298 | 78 | 6 | 0 | failed: Options at decision 78 |
| 494 | 108 of 154 | 107 | 4 | 0 | failed: Table at decision 107 |
| 495 | 193 of 193 | 193 | 182 | 0 | ok |
| 496 | 141 of 202 | 141 | 74 | 0 | failed: Reveals at decision 140 |
| 497 | 100 of 100 | 100 | 53 | 0 | ok |
| 498 | 364 of 364 | 363 | 267 | 0 | failed: Gap at decision 363 |
| 499 | 65 of 268 | 64 | 4 | 0 | failed: Options at decision 64 |
| 500 | 218 of 218 | 218 | 6 | 0 | ok |
| 501 | 233 of 233 | 233 | 8 | 0 | ok |
| 502 | 85 of 165 | 84 | 4 | 0 | failed: Table at decision 84 |
| 503 | 119 of 219 | 118 | 2 | 0 | failed: Gap at decision 118 |
| 504 | 177 of 177 | 177 | 72 | 0 | ok |
| 505 | 213 of 213 | 213 | 132 | 0 | ok |
| 506 | 199 of 248 | 198 | 114 | 0 | failed: Table at decision 198 |
| 507 | 256 of 256 | 256 | 163 | 0 | ok |
| 508 | 220 of 220 | 220 | 107 | 0 | ok |
| 509 | 16 of 272 | 16 | 1 | 0 | failed: Reveals at decision 15 |
| 510 | 56 of 169 | 55 | 10 | 0 | failed: Table at decision 55 |
| 511 | 215 of 215 | 215 | 141 | 0 | ok |
| 512 | 74 of 208 | 73 | 9 | 0 | failed: Table at decision 73 |
| 513 | 217 of 217 | 217 | 175 | 0 | ok |
| 514 | 104 of 179 | 103 | 1 | 0 | failed: Options at decision 103 |
| 515 | 145 of 174 | 144 | 10 | 0 | failed: Table at decision 144 |
| 516 | 230 of 230 | 230 | 158 | 0 | ok |
| 517 | 85 of 162 | 84 | 10 | 0 | failed: Table at decision 84 |
| 518 | 234 of 234 | 234 | 183 | 0 | ok |
| 519 | 68 of 159 | 67 | 4 | 0 | failed: Options at decision 67 |
| 520 | 143 of 143 | 143 | 4 | 0 | ok |
| 521 | 177 of 177 | 177 | 4 | 0 | ok |
| 522 | 206 of 206 | 206 | 104 | 0 | ok |
| 523 | 118 of 118 | 118 | 7 | 0 | ok |
| 524 | 114 of 207 | 113 | 13 | 0 | failed: Table at decision 113 |
| 525 | 161 of 161 | 161 | 79 | 0 | ok |
| 526 | 113 of 181 | 112 | 3 | 0 | failed: Options at decision 112 |
| 527 | 211 of 211 | 211 | 102 | 0 | ok |
| 528 | 125 of 125 | 125 | 10 | 0 | ok |
| 529 | 60 of 234 | 59 | 5 | 0 | failed: Table at decision 59 |
| 530 | 155 of 201 | 154 | 3 | 0 | failed: Table at decision 154 |
| 531 | 143 of 143 | 143 | 3 | 0 | ok |
| 532 | 204 of 204 | 204 | 99 | 0 | ok |
| 533 | 153 of 153 | 153 | 73 | 0 | ok |
| 534 | 206 of 206 | 206 | 158 | 0 | ok |
| 535 | 179 of 179 | 179 | 63 | 0 | ok |
| 536 | 159 of 159 | 159 | 27 | 0 | ok |
| 537 | 261 of 261 | 261 | 218 | 0 | ok |
| 538 | 168 of 168 | 168 | 4 | 0 | ok |
| 539 | 202 of 202 | 202 | 70 | 0 | ok |
| 540 | 163 of 163 | 163 | 103 | 0 | ok |
| 541 | 212 of 212 | 212 | 169 | 0 | ok |
| 542 | 149 of 149 | 149 | 15 | 0 | ok |
| 543 | 128 of 154 | 127 | 30 | 0 | failed: Table at decision 127 |
| 544 | 195 of 195 | 195 | 129 | 0 | ok |
| 545 | 117 of 117 | 117 | 3 | 0 | ok |
| 546 | 181 of 181 | 181 | 79 | 0 | ok |
| 547 | 34 of 203 | 34 | 3 | 0 | failed: Reveals at decision 33 |
| 548 | 272 of 272 | 272 | 136 | 0 | ok |
| 549 | 218 of 218 | 218 | 9 | 0 | ok |
| 550 | 236 of 236 | 236 | 93 | 0 | ok |
| 551 | 195 of 195 | 195 | 6 | 0 | ok |
| 552 | 187 of 187 | 187 | 124 | 0 | ok |
| 553 | 237 of 237 | 237 | 186 | 0 | ok |
| 554 | 153 of 153 | 153 | 30 | 0 | ok |
| 555 | 311 of 311 | 311 | 232 | 0 | ok |
| 556 | 161 of 161 | 161 | 42 | 0 | ok |
| 557 | 170 of 197 | 169 | 42 | 0 | failed: Options at decision 169 |
| 558 | 187 of 187 | 187 | 139 | 0 | ok |
| 559 | 135 of 135 | 135 | 93 | 0 | ok |
| 560 | 62 of 144 | 61 | 5 | 0 | failed: Table at decision 61 |
| 561 | 167 of 167 | 167 | 2 | 0 | ok |
| 562 | 95 of 264 | 95 | 5 | 0 | failed: Reveals at decision 94 |
| 563 | 214 of 214 | 214 | 202 | 0 | ok |
| 564 | 251 of 261 | 250 | 184 | 0 | failed: Table at decision 250 |
| 565 | 227 of 227 | 227 | 6 | 0 | ok |
| 566 | 84 of 150 | 83 | 15 | 0 | failed: Table at decision 83 |
| 567 | 32 of 157 | 32 | 3 | 0 | failed: Reveals at decision 31 |
| 568 | 213 of 213 | 213 | 76 | 0 | ok |
| 569 | 151 of 225 | 151 | 102 | 0 | failed: Reveals at decision 150 |
| 570 | 196 of 196 | 196 | 168 | 0 | ok |
| 571 | 173 of 173 | 173 | 146 | 0 | ok |
| 572 | 179 of 179 | 179 | 6 | 0 | ok |
| 573 | 144 of 144 | 144 | 5 | 0 | ok |
| 574 | 182 of 182 | 182 | 5 | 0 | ok |
| 575 | 172 of 172 | 172 | 8 | 0 | ok |
| 576 | 115 of 115 | 115 | 6 | 0 | ok |
| 577 | 236 of 236 | 236 | 60 | 0 | ok |
| 578 | 52 of 215 | 52 | 5 | 0 | failed: Reveals at decision 51 |
| 579 | 277 of 277 | 277 | 175 | 0 | ok |
| 580 | 137 of 137 | 137 | 7 | 0 | ok |
| 581 | 201 of 201 | 201 | 68 | 0 | ok |
| 582 | 262 of 262 | 262 | 213 | 0 | ok |
| 583 | 164 of 164 | 164 | 11 | 0 | ok |
| 584 | 109 of 109 | 109 | 27 | 0 | ok |
| 585 | 48 of 127 | 47 | 5 | 0 | failed: Table at decision 47 |
| 586 | 299 of 299 | 299 | 9 | 0 | ok |
| 587 | 120 of 211 | 119 | 21 | 0 | failed: Table at decision 119 |
| 588 | 207 of 207 | 207 | 136 | 0 | ok |
| 589 | 96 of 178 | 95 | 21 | 0 | failed: Options at decision 95 |
| 590 | 54 of 81 | 53 | 8 | 0 | failed: Table at decision 53 |
| 591 | 163 of 163 | 163 | 12 | 0 | ok |
| 592 | 101 of 231 | 100 | 4 | 0 | failed: Table at decision 100 |
| 593 | 126 of 126 | 126 | 111 | 0 | ok |
| 594 | 44 of 158 | 44 | 3 | 0 | failed: Reveals at decision 43 |
| 595 | 163 of 163 | 163 | 5 | 0 | ok |
| 596 | 202 of 202 | 202 | 114 | 0 | ok |
| 597 | 168 of 168 | 168 | 46 | 0 | ok |
| 598 | 184 of 184 | 184 | 142 | 0 | ok |
| 599 | 168 of 168 | 168 | 59 | 0 | ok |
| 600 | 159 of 159 | 159 | 57 | 0 | ok |
| 601 | 183 of 218 | 182 | 124 | 0 | failed: Options at decision 182 |
| 602 | 44 of 285 | 43 | 3 | 0 | failed: Table at decision 43 |
| 603 | 258 of 258 | 258 | 196 | 0 | ok |
| 604 | 229 of 229 | 229 | 98 | 0 | ok |
| 605 | 171 of 171 | 171 | 3 | 0 | ok |
| 606 | 170 of 170 | 170 | 4 | 0 | ok |
| 607 | 226 of 226 | 226 | 60 | 0 | ok |
| 608 | 241 of 241 | 241 | 176 | 0 | ok |
| 609 | 159 of 159 | 159 | 3 | 0 | ok |
| 610 | 192 of 192 | 192 | 173 | 0 | ok |
| 611 | 210 of 210 | 210 | 108 | 0 | ok |
| 612 | 235 of 235 | 235 | 86 | 0 | ok |
| 613 | 190 of 213 | 189 | 10 | 0 | failed: Table at decision 189 |
| 614 | 45 of 125 | 45 | 2 | 0 | failed: Reveals at decision 44 |
| 615 | 235 of 310 | 234 | 129 | 0 | failed: Table at decision 234 |
| 616 | 74 of 169 | 73 | 4 | 0 | failed: Options at decision 73 |
| 617 | 116 of 191 | 115 | 2 | 0 | failed: Options at decision 115 |
| 618 | 195 of 195 | 195 | 57 | 0 | ok |
| 619 | 146 of 146 | 146 | 3 | 0 | ok |
| 620 | 191 of 191 | 190 | 87 | 0 | ok |
| 621 | 68 of 153 | 67 | 3 | 0 | failed: Options at decision 67 |
| 622 | 109 of 198 | 108 | 6 | 0 | failed: Options at decision 108 |
| 623 | 190 of 190 | 190 | 7 | 0 | ok |
| 624 | 177 of 177 | 177 | 5 | 0 | ok |
| 625 | 82 of 149 | 81 | 3 | 0 | failed: Table at decision 81 |
| 626 | 244 of 244 | 244 | 99 | 0 | ok |
| 627 | 167 of 167 | 167 | 4 | 0 | ok |
| 628 | 27 of 172 | 26 | 4 | 0 | failed: Table at decision 26 |
| 629 | 203 of 203 | 203 | 156 | 0 | ok |
| 630 | 204 of 204 | 204 | 136 | 0 | ok |
| 631 | 199 of 199 | 199 | 183 | 0 | ok |
| 632 | 32 of 167 | 32 | 3 | 0 | failed: Reveals at decision 31 |
| 633 | 188 of 188 | 188 | 147 | 0 | ok |
| 634 | 107 of 203 | 106 | 3 | 0 | failed: Options at decision 106 |
| 635 | 71 of 177 | 70 | 4 | 0 | failed: Options at decision 70 |
| 636 | 166 of 166 | 166 | 74 | 0 | ok |
| 637 | 199 of 213 | 198 | 152 | 0 | failed: Options at decision 198 |
| 638 | 235 of 235 | 235 | 92 | 0 | ok |
| 639 | 249 of 249 | 249 | 176 | 0 | ok |
| 640 | 164 of 164 | 164 | 5 | 0 | ok |
| 641 | 207 of 207 | 207 | 193 | 0 | ok |
| 642 | 126 of 126 | 126 | 3 | 0 | ok |
| 643 | 102 of 194 | 101 | 7 | 0 | failed: Table at decision 101 |
| 644 | 172 of 172 | 172 | 105 | 0 | ok |
| 645 | 252 of 252 | 252 | 206 | 0 | ok |
| 646 | 96 of 211 | 95 | 5 | 0 | failed: Options at decision 95 |
| 647 | 183 of 183 | 183 | 120 | 0 | ok |
| 648 | 90 of 157 | 89 | 5 | 0 | failed: Options at decision 89 |
| 649 | 64 of 142 | 63 | 8 | 0 | failed: Options at decision 63 |
| 650 | 211 of 211 | 211 | 4 | 0 | ok |
| 651 | 191 of 207 | 190 | 156 | 0 | failed: Options at decision 190 |
| 652 | 180 of 180 | 180 | 2 | 0 | ok |
| 653 | 196 of 196 | 196 | 13 | 0 | ok |
| 654 | 152 of 152 | 152 | 2 | 0 | ok |
| 655 | 53 of 141 | 52 | 4 | 0 | failed: Options at decision 52 |
| 656 | 129 of 176 | 129 | 3 | 0 | failed: Reveals at decision 128 |
| 657 | 130 of 211 | 129 | 70 | 0 | failed: Table at decision 129 |
| 658 | 192 of 192 | 192 | 170 | 0 | ok |
| 659 | 147 of 147 | 147 | 27 | 0 | ok |
| 660 | 261 of 261 | 261 | 154 | 0 | ok |
| 661 | 158 of 158 | 158 | 4 | 0 | ok |
| 662 | 173 of 173 | 173 | 83 | 0 | ok |
| 663 | 123 of 199 | 122 | 8 | 0 | failed: Options at decision 122 |
| 664 | 172 of 172 | 172 | 60 | 0 | ok |
| 665 | 37 of 151 | 37 | 2 | 0 | failed: Reveals at decision 36 |
| 666 | 54 of 203 | 53 | 5 | 0 | failed: Options at decision 53 |
| 667 | 234 of 234 | 234 | 137 | 0 | ok |
| 668 | 182 of 182 | 182 | 34 | 0 | ok |
| 669 | 191 of 191 | 191 | 133 | 0 | ok |
| 670 | 113 of 201 | 112 | 42 | 0 | failed: Options at decision 112 |
| 671 | 204 of 204 | 204 | 116 | 0 | ok |
| 672 | 206 of 206 | 206 | 118 | 0 | ok |
| 673 | 137 of 137 | 137 | 6 | 0 | ok |
| 674 | 35 of 178 | 34 | 6 | 0 | failed: Options at decision 34 |
| 675 | 116 of 181 | 115 | 5 | 0 | failed: Table at decision 115 |
| 676 | 36 of 133 | 36 | 3 | 0 | failed: Reveals at decision 35 |
| 677 | 203 of 203 | 203 | 53 | 0 | ok |
| 678 | 24 of 128 | 24 | 3 | 0 | failed: Reveals at decision 23 |
| 679 | 184 of 184 | 184 | 112 | 0 | ok |
| 680 | 216 of 216 | 216 | 126 | 0 | ok |
| 681 | 52 of 198 | 51 | 2 | 0 | failed: Options at decision 51 |
| 682 | 221 of 221 | 221 | 134 | 0 | ok |
| 683 | 22 of 245 | 22 | 1 | 0 | failed: Reveals at decision 21 |
| 684 | 179 of 179 | 179 | 93 | 0 | ok |
| 685 | 30 of 198 | 29 | 6 | 0 | failed: Table at decision 29 |
| 686 | 194 of 244 | 193 | 104 | 0 | failed: Table at decision 193 |
| 687 | 59 of 155 | 58 | 2 | 0 | failed: Options at decision 58 |
| 688 | 204 of 204 | 204 | 64 | 0 | ok |
| 689 | 215 of 215 | 215 | 109 | 0 | ok |
| 690 | 35 of 152 | 34 | 14 | 0 | failed: Options at decision 34 |
| 691 | 127 of 156 | 126 | 5 | 0 | failed: Options at decision 126 |
| 692 | 74 of 243 | 73 | 4 | 0 | failed: Table at decision 73 |
| 693 | 261 of 261 | 261 | 213 | 0 | ok |
| 694 | 188 of 188 | 188 | 83 | 0 | ok |
| 695 | 124 of 170 | 123 | 13 | 0 | failed: Table at decision 123 |
| 696 | 196 of 196 | 196 | 57 | 0 | ok |
| 697 | 42 of 229 | 42 | 1 | 0 | failed: Reveals at decision 41 |
| 698 | 177 of 177 | 177 | 109 | 0 | ok |
| 699 | 146 of 215 | 145 | 6 | 0 | failed: Options at decision 145 |
| 700 | 290 of 290 | 290 | 156 | 0 | ok |
| 701 | 236 of 236 | 236 | 220 | 0 | ok |
| 702 | 196 of 196 | 196 | 49 | 0 | ok |
| 703 | 160 of 215 | 159 | 99 | 0 | failed: Table at decision 159 |
| 704 | 111 of 116 | 110 | 6 | 0 | failed: Table at decision 110 |
| 705 | 102 of 149 | 101 | 6 | 0 | failed: Table at decision 101 |
| 706 | 184 of 249 | 183 | 130 | 0 | failed: Table at decision 183 |
| 707 | 194 of 194 | 194 | 91 | 0 | ok |
| 708 | 117 of 218 | 116 | 8 | 0 | failed: Options at decision 116 |
| 709 | 187 of 187 | 187 | 7 | 0 | ok |
| 710 | 177 of 177 | 177 | 8 | 0 | ok |
| 711 | 179 of 179 | 179 | 60 | 0 | ok |
| 712 | 229 of 229 | 229 | 3 | 0 | ok |
| 713 | 208 of 208 | 208 | 151 | 0 | ok |
| 714 | 51 of 116 | 51 | 3 | 0 | failed: Reveals at decision 50 |
| 715 | 168 of 168 | 168 | 6 | 0 | ok |
| 716 | 214 of 214 | 214 | 93 | 0 | ok |
| 717 | 129 of 129 | 129 | 8 | 0 | ok |
| 718 | 244 of 244 | 244 | 4 | 0 | ok |
| 719 | 249 of 249 | 249 | 6 | 0 | ok |
| 720 | 99 of 186 | 98 | 26 | 0 | failed: Table at decision 98 |
| 721 | 143 of 143 | 143 | 98 | 0 | ok |
| 722 | 283 of 283 | 283 | 193 | 0 | ok |
| 723 | 130 of 217 | 129 | 9 | 0 | failed: Table at decision 129 |
| 724 | 241 of 241 | 241 | 173 | 0 | ok |
| 725 | 190 of 190 | 190 | 5 | 0 | ok |
| 726 | 134 of 238 | 133 | 45 | 0 | failed: Table at decision 133 |
| 727 | 45 of 153 | 44 | 5 | 0 | failed: Options at decision 44 |
| 728 | 136 of 136 | 136 | 77 | 0 | ok |
| 729 | 196 of 196 | 196 | 15 | 0 | ok |
| 730 | 321 of 321 | 321 | 201 | 0 | ok |
| 731 | 145 of 212 | 144 | 5 | 0 | failed: Table at decision 144 |
| 732 | 177 of 177 | 177 | 60 | 0 | ok |
| 733 | 167 of 167 | 167 | 123 | 0 | ok |
| 734 | 183 of 183 | 183 | 116 | 0 | ok |
| 735 | 157 of 194 | 156 | 96 | 0 | failed: Table at decision 156 |
| 736 | 169 of 169 | 169 | 58 | 0 | ok |
| 737 | 241 of 241 | 241 | 173 | 0 | ok |
| 738 | 249 of 249 | 249 | 4 | 0 | ok |
| 739 | 156 of 156 | 156 | 5 | 0 | ok |
| 740 | 95 of 186 | 94 | 1 | 0 | failed: Table at decision 94 |
| 741 | 202 of 237 | 201 | 73 | 0 | failed: Gap at decision 201 |
| 742 | 127 of 171 | 126 | 5 | 0 | failed: Table at decision 126 |
| 743 | 155 of 155 | 155 | 5 | 0 | ok |
| 744 | 172 of 247 | 171 | 76 | 0 | failed: Options at decision 171 |
| 745 | 129 of 185 | 128 | 85 | 0 | failed: Options at decision 128 |
| 746 | 321 of 321 | 321 | 258 | 0 | ok |
| 747 | 131 of 230 | 130 | 7 | 0 | failed: Options at decision 130 |
| 748 | 283 of 283 | 283 | 119 | 0 | ok |
| 749 | 111 of 119 | 110 | 10 | 0 | failed: Table at decision 110 |
| 750 | 137 of 137 | 137 | 6 | 0 | ok |
| 751 | 228 of 228 | 228 | 121 | 0 | ok |
| 752 | 61 of 247 | 61 | 3 | 0 | failed: Reveals at decision 60 |
| 753 | 166 of 166 | 166 | 11 | 0 | ok |
| 754 | 153 of 199 | 152 | 15 | 0 | failed: Table at decision 152 |
| 755 | 120 of 163 | 119 | 63 | 0 | failed: Table at decision 119 |
| 756 | 250 of 250 | 250 | 156 | 0 | ok |
| 757 | 94 of 164 | 93 | 6 | 0 | failed: Options at decision 93 |
| 758 | 139 of 167 | 138 | 4 | 0 | failed: Table at decision 138 |
| 759 | 145 of 145 | 145 | 4 | 0 | ok |
| 760 | 138 of 138 | 138 | 95 | 0 | ok |
| 761 | 195 of 195 | 195 | 151 | 0 | ok |
| 762 | 221 of 221 | 221 | 5 | 0 | ok |
| 763 | 151 of 151 | 151 | 7 | 0 | ok |
| 764 | 30 of 177 | 30 | 3 | 0 | failed: Reveals at decision 29 |
| 765 | 203 of 203 | 203 | 153 | 0 | ok |
| 766 | 60 of 243 | 59 | 4 | 0 | failed: Table at decision 59 |
| 767 | 26 of 161 | 26 | 3 | 0 | failed: Reveals at decision 25 |
| 768 | 163 of 199 | 162 | 49 | 0 | failed: Options at decision 162 |
| 769 | 201 of 201 | 201 | 88 | 0 | ok |
| 770 | 53 of 188 | 52 | 1 | 0 | failed: Table at decision 52 |
| 771 | 194 of 194 | 194 | 140 | 0 | ok |
| 772 | 194 of 194 | 194 | 108 | 0 | ok |
| 773 | 214 of 214 | 214 | 151 | 0 | ok |
| 774 | 147 of 239 | 146 | 67 | 0 | failed: Table at decision 146 |
| 775 | 172 of 172 | 172 | 5 | 0 | ok |
| 776 | 277 of 277 | 277 | 182 | 0 | ok |
| 777 | 201 of 201 | 201 | 59 | 0 | ok |
| 778 | 103 of 261 | 102 | 5 | 0 | failed: Table at decision 102 |
| 779 | 158 of 158 | 158 | 8 | 0 | ok |
| 780 | 184 of 184 | 184 | 6 | 0 | ok |
| 781 | 192 of 231 | 192 | 87 | 0 | failed: Reveals at decision 191 |
| 782 | 211 of 211 | 211 | 54 | 0 | ok |
| 783 | 57 of 319 | 57 | 2 | 0 | failed: Reveals at decision 56 |
| 784 | 138 of 138 | 138 | 9 | 0 | ok |
| 785 | 296 of 296 | 296 | 27 | 0 | ok |
| 786 | 38 of 174 | 38 | 1 | 0 | failed: Reveals at decision 37 |
| 787 | 301 of 301 | 301 | 24 | 0 | ok |
| 788 | 193 of 193 | 193 | 133 | 0 | ok |
| 789 | 138 of 138 | 138 | 6 | 0 | ok |
| 790 | 246 of 246 | 246 | 86 | 0 | ok |
| 791 | 206 of 206 | 206 | 76 | 0 | ok |
| 792 | 114 of 165 | 113 | 33 | 0 | failed: Options at decision 113 |
| 793 | 25 of 103 | 24 | 1 | 0 | failed: Options at decision 24 |
| 794 | 116 of 116 | 116 | 5 | 0 | ok |
| 795 | 213 of 213 | 213 | 8 | 0 | ok |
| 796 | 191 of 191 | 191 | 78 | 0 | ok |
| 797 | 172 of 172 | 172 | 84 | 0 | ok |
| 798 | 99 of 177 | 98 | 3 | 0 | failed: Table at decision 98 |
| 799 | 121 of 121 | 121 | 4 | 0 | ok |
| 800 | 151 of 151 | 151 | 142 | 0 | ok |
| 801 | 235 of 235 | 235 | 112 | 0 | ok |
| 802 | 72 of 147 | 71 | 4 | 0 | failed: Options at decision 71 |
| 803 | 153 of 223 | 152 | 128 | 0 | failed: Table at decision 152 |
| 804 | 165 of 212 | 164 | 107 | 0 | failed: Table at decision 164 |
| 805 | 137 of 137 | 137 | 7 | 0 | ok |
| 806 | 130 of 130 | 130 | 7 | 0 | ok |
| 807 | 205 of 205 | 205 | 50 | 0 | ok |
| 808 | 205 of 205 | 205 | 14 | 0 | ok |
| 809 | 229 of 229 | 229 | 160 | 0 | ok |
| 810 | 170 of 170 | 170 | 9 | 0 | ok |
| 811 | 60 of 138 | 59 | 43 | 0 | failed: Table at decision 59 |
| 812 | 192 of 192 | 192 | 166 | 0 | ok |
| 813 | 149 of 149 | 149 | 91 | 0 | ok |
| 814 | 100 of 174 | 99 | 9 | 0 | failed: Table at decision 99 |
| 815 | 252 of 252 | 252 | 185 | 0 | ok |
| 816 | 190 of 190 | 190 | 120 | 0 | ok |
| 817 | 202 of 202 | 202 | 74 | 0 | ok |
| 818 | 287 of 287 | 287 | 201 | 0 | ok |
| 819 | 36 of 164 | 35 | 4 | 0 | failed: Table at decision 35 |
| 820 | 259 of 259 | 259 | 67 | 0 | ok |
| 821 | 182 of 182 | 182 | 28 | 0 | ok |
| 822 | 166 of 166 | 166 | 36 | 0 | ok |
| 823 | 151 of 151 | 151 | 4 | 0 | ok |
| 824 | 88 of 216 | 88 | 4 | 0 | failed: Reveals at decision 87 |
| 825 | 163 of 163 | 163 | 5 | 0 | ok |
| 826 | 33 of 138 | 32 | 1 | 0 | failed: Options at decision 32 |
| 827 | 250 of 250 | 250 | 158 | 0 | ok |
| 828 | 207 of 207 | 207 | 135 | 0 | ok |
| 829 | 166 of 166 | 166 | 42 | 0 | ok |
| 830 | 204 of 204 | 204 | 9 | 0 | ok |
| 831 | 89 of 236 | 88 | 5 | 0 | failed: Table at decision 88 |
| 832 | 235 of 235 | 235 | 177 | 0 | ok |
| 833 | 142 of 142 | 142 | 7 | 0 | ok |
| 834 | 202 of 202 | 202 | 124 | 0 | ok |
| 835 | 257 of 257 | 257 | 185 | 0 | ok |
| 836 | 73 of 112 | 72 | 5 | 0 | failed: Options at decision 72 |
| 837 | 114 of 195 | 114 | 68 | 0 | failed: Reveals at decision 113 |
| 838 | 201 of 201 | 201 | 25 | 0 | ok |
| 839 | 77 of 142 | 76 | 4 | 0 | failed: Options at decision 76 |
| 840 | 56 of 122 | 55 | 2 | 0 | failed: Options at decision 55 |
| 841 | 177 of 254 | 176 | 4 | 0 | failed: Options at decision 176 |
| 842 | 61 of 196 | 60 | 2 | 0 | failed: Table at decision 60 |
| 843 | 175 of 175 | 175 | 136 | 0 | ok |
| 844 | 31 of 204 | 31 | 3 | 0 | failed: Reveals at decision 30 |
| 845 | 208 of 208 | 208 | 68 | 0 | ok |
| 846 | 50 of 129 | 49 | 2 | 0 | failed: Table at decision 49 |
| 847 | 180 of 180 | 180 | 105 | 0 | ok |
| 848 | 121 of 249 | 120 | 7 | 0 | failed: Options at decision 120 |
| 849 | 102 of 220 | 102 | 59 | 0 | failed: Reveals at decision 101 |
| 850 | 201 of 201 | 201 | 9 | 0 | ok |
| 851 | 262 of 262 | 262 | 6 | 0 | ok |
| 852 | 189 of 189 | 189 | 76 | 0 | ok |
| 853 | 220 of 220 | 220 | 89 | 0 | ok |
| 854 | 172 of 172 | 172 | 49 | 0 | ok |
| 855 | 117 of 295 | 117 | 4 | 0 | failed: Reveals at decision 116 |
| 856 | 124 of 240 | 123 | 31 | 0 | failed: Options at decision 123 |
| 857 | 119 of 215 | 118 | 3 | 0 | failed: Table at decision 118 |
| 858 | 208 of 208 | 208 | 164 | 0 | ok |
| 859 | 286 of 286 | 286 | 196 | 0 | ok |
| 860 | 182 of 182 | 182 | 102 | 0 | ok |
| 861 | 30 of 229 | 29 | 4 | 0 | failed: Table at decision 29 |
| 862 | 222 of 222 | 222 | 20 | 0 | ok |
| 863 | 195 of 195 | 195 | 46 | 0 | ok |
| 864 | 118 of 163 | 117 | 51 | 0 | failed: Table at decision 117 |
| 865 | 93 of 186 | 92 | 7 | 0 | failed: Options at decision 92 |
| 866 | 201 of 201 | 201 | 5 | 0 | ok |
| 867 | 150 of 150 | 150 | 81 | 0 | ok |
| 868 | 29 of 201 | 29 | 2 | 0 | failed: Reveals at decision 28 |
| 869 | 200 of 200 | 200 | 131 | 0 | ok |
| 870 | 169 of 169 | 169 | 7 | 0 | ok |
| 871 | 178 of 178 | 178 | 77 | 0 | ok |
| 872 | 71 of 173 | 70 | 4 | 0 | failed: Options at decision 70 |
| 873 | 135 of 282 | 134 | 7 | 0 | failed: Table at decision 134 |
| 874 | 293 of 293 | 293 | 125 | 0 | ok |
| 875 | 268 of 268 | 268 | 197 | 0 | ok |
| 876 | 108 of 220 | 107 | 59 | 0 | failed: Options at decision 107 |
| 877 | 235 of 283 | 234 | 81 | 0 | failed: Table at decision 234 |
| 878 | 209 of 209 | 209 | 150 | 0 | ok |
| 879 | 210 of 210 | 210 | 109 | 0 | ok |
| 880 | 78 of 177 | 77 | 1 | 0 | failed: Table at decision 77 |
| 881 | 113 of 113 | 113 | 1 | 0 | ok |
| 882 | 52 of 184 | 51 | 1 | 0 | failed: Table at decision 51 |
| 883 | 113 of 206 | 112 | 18 | 0 | failed: Table at decision 112 |
| 884 | 36 of 216 | 36 | 3 | 0 | failed: Reveals at decision 35 |
| 885 | 161 of 161 | 161 | 74 | 0 | ok |
| 886 | 42 of 247 | 42 | 1 | 0 | failed: Reveals at decision 41 |
| 887 | 281 of 281 | 281 | 67 | 0 | ok |
| 888 | 328 of 328 | 328 | 121 | 0 | ok |
| 889 | 26 of 146 | 25 | 3 | 0 | failed: Table at decision 25 |
| 890 | 190 of 190 | 190 | 95 | 0 | ok |
| 891 | 263 of 263 | 263 | 166 | 0 | ok |
| 892 | 104 of 104 | 104 | 68 | 0 | ok |
| 893 | 204 of 204 | 204 | 126 | 0 | ok |
| 894 | 125 of 189 | 124 | 4 | 0 | failed: Table at decision 124 |
| 895 | 123 of 252 | 122 | 25 | 0 | failed: Options at decision 122 |
| 896 | 210 of 210 | 210 | 111 | 0 | ok |
| 897 | 101 of 194 | 100 | 23 | 0 | failed: Options at decision 100 |
| 898 | 225 of 225 | 225 | 10 | 0 | ok |
| 899 | 306 of 306 | 306 | 87 | 0 | ok |
| 900 | 113 of 181 | 112 | 15 | 0 | failed: Options at decision 112 |
| 901 | 247 of 247 | 247 | 165 | 0 | ok |
| 902 | 128 of 128 | 128 | 11 | 0 | ok |
| 903 | 170 of 176 | 169 | 12 | 0 | failed: Table at decision 169 |
| 904 | 221 of 221 | 221 | 106 | 0 | ok |
| 905 | 214 of 214 | 214 | 57 | 0 | ok |
| 906 | 111 of 175 | 110 | 6 | 0 | failed: Options at decision 110 |
| 907 | 163 of 163 | 163 | 42 | 0 | ok |
| 908 | 167 of 167 | 167 | 112 | 0 | ok |
| 909 | 244 of 244 | 244 | 142 | 0 | ok |
| 910 | 56 of 235 | 55 | 2 | 0 | failed: Options at decision 55 |
| 911 | 213 of 213 | 213 | 168 | 0 | ok |
| 912 | 257 of 257 | 257 | 113 | 0 | ok |
| 913 | 159 of 282 | 158 | 5 | 0 | failed: Table at decision 158 |
| 914 | 182 of 182 | 182 | 4 | 0 | ok |
| 915 | 178 of 178 | 178 | 3 | 0 | ok |
| 916 | 217 of 217 | 217 | 94 | 0 | ok |
| 917 | 33 of 172 | 32 | 2 | 0 | failed: Options at decision 32 |
| 918 | 181 of 181 | 181 | 46 | 0 | ok |
| 919 | 175 of 175 | 174 | 103 | 0 | ok |
| 920 | 219 of 219 | 219 | 57 | 0 | ok |
| 921 | 177 of 177 | 177 | 112 | 0 | ok |
| 922 | 65 of 225 | 64 | 1 | 0 | failed: Options at decision 64 |
| 923 | 160 of 290 | 159 | 116 | 0 | failed: Table at decision 159 |
| 924 | 170 of 170 | 170 | 6 | 0 | ok |
| 925 | 275 of 275 | 275 | 135 | 0 | ok |
| 926 | 217 of 217 | 217 | 106 | 0 | ok |
| 927 | 151 of 151 | 151 | 59 | 0 | ok |
| 928 | 154 of 154 | 154 | 8 | 0 | ok |
| 929 | 188 of 188 | 188 | 4 | 0 | ok |
| 930 | 208 of 208 | 208 | 90 | 0 | ok |
| 931 | 75 of 190 | 74 | 2 | 0 | failed: Table at decision 74 |
| 932 | 160 of 160 | 160 | 4 | 0 | ok |
| 933 | 174 of 174 | 174 | 123 | 0 | ok |
| 934 | 228 of 228 | 228 | 92 | 0 | ok |
| 935 | 163 of 167 | 162 | 35 | 0 | failed: Table at decision 162 |
| 936 | 285 of 293 | 284 | 216 | 0 | failed: Gap at decision 284 |
| 937 | 285 of 285 | 285 | 140 | 0 | ok |
| 938 | 190 of 190 | 190 | 60 | 0 | ok |
| 939 | 217 of 217 | 217 | 79 | 0 | ok |
| 940 | 194 of 194 | 194 | 7 | 0 | ok |
| 941 | 125 of 215 | 125 | 7 | 0 | failed: Reveals at decision 124 |
| 942 | 238 of 238 | 238 | 198 | 0 | ok |
| 943 | 130 of 130 | 130 | 5 | 0 | ok |
| 944 | 233 of 233 | 233 | 201 | 0 | ok |
| 945 | 107 of 178 | 106 | 3 | 0 | failed: Table at decision 106 |
| 946 | 243 of 243 | 243 | 157 | 0 | ok |
| 947 | 162 of 162 | 162 | 41 | 0 | ok |
| 948 | 255 of 255 | 255 | 171 | 0 | ok |
| 949 | 112 of 112 | 112 | 7 | 0 | ok |
| 950 | 219 of 219 | 219 | 123 | 0 | ok |
| 951 | 218 of 218 | 218 | 111 | 0 | ok |
| 952 | 88 of 218 | 87 | 3 | 0 | failed: Table at decision 87 |
| 953 | 29 of 191 | 28 | 1 | 0 | failed: Options at decision 28 |
| 954 | 44 of 218 | 44 | 4 | 0 | failed: Reveals at decision 43 |
| 955 | 173 of 173 | 173 | 11 | 0 | ok |
| 956 | 71 of 209 | 70 | 8 | 0 | failed: Table at decision 70 |
| 957 | 252 of 252 | 252 | 112 | 0 | ok |
| 958 | 45 of 221 | 45 | 7 | 0 | failed: Reveals at decision 44 |
| 959 | 74 of 216 | 73 | 59 | 0 | failed: Options at decision 73 |
| 960 | 202 of 202 | 202 | 3 | 0 | ok |
| 961 | 139 of 139 | 139 | 2 | 0 | ok |
| 962 | 23 of 177 | 23 | 2 | 0 | failed: Reveals at decision 22 |
| 963 | 27 of 251 | 27 | 1 | 0 | failed: Reveals at decision 26 |
| 964 | 220 of 220 | 220 | 36 | 0 | ok |
| 965 | 150 of 195 | 149 | 2 | 0 | failed: Gap at decision 149 |
| 966 | 209 of 209 | 209 | 18 | 0 | ok |
| 967 | 255 of 255 | 255 | 73 | 0 | ok |
| 968 | 150 of 150 | 150 | 5 | 0 | ok |
| 969 | 210 of 210 | 210 | 164 | 0 | ok |
| 970 | 184 of 184 | 184 | 85 | 0 | ok |
| 971 | 213 of 213 | 213 | 130 | 0 | ok |
| 972 | 137 of 262 | 136 | 5 | 0 | failed: Table at decision 136 |
| 973 | 167 of 211 | 166 | 7 | 0 | failed: Table at decision 166 |
| 974 | 260 of 260 | 260 | 33 | 0 | ok |
| 975 | 119 of 176 | 118 | 4 | 0 | failed: Table at decision 118 |
| 976 | 75 of 152 | 74 | 3 | 0 | failed: Table at decision 74 |
| 977 | 171 of 201 | 170 | 127 | 0 | failed: Table at decision 170 |
| 978 | 55 of 149 | 54 | 1 | 0 | failed: Options at decision 54 |
| 979 | 89 of 173 | 88 | 27 | 0 | failed: Options at decision 88 |
| 980 | 193 of 193 | 193 | 165 | 0 | ok |
| 981 | 198 of 198 | 198 | 13 | 0 | ok |
| 982 | 158 of 173 | 157 | 3 | 0 | failed: Table at decision 157 |
| 983 | 135 of 135 | 135 | 5 | 0 | ok |
| 984 | 125 of 125 | 125 | 8 | 0 | ok |
| 985 | 198 of 198 | 198 | 160 | 0 | ok |
| 986 | 178 of 178 | 178 | 4 | 0 | ok |
| 987 | 171 of 171 | 171 | 54 | 0 | ok |
| 988 | 171 of 171 | 171 | 5 | 0 | ok |
| 989 | 29 of 133 | 28 | 2 | 0 | failed: Options at decision 28 |
| 990 | 249 of 249 | 249 | 174 | 0 | ok |
| 991 | 290 of 290 | 290 | 104 | 0 | ok |
| 992 | 212 of 212 | 212 | 14 | 0 | ok |
| 993 | 175 of 214 | 174 | 124 | 0 | failed: Table at decision 174 |
| 994 | 264 of 264 | 264 | 4 | 0 | ok |
| 995 | 149 of 149 | 149 | 61 | 0 | ok |
| 996 | 228 of 228 | 228 | 113 | 0 | ok |
| 997 | 156 of 156 | 156 | 108 | 0 | ok |
| 998 | 265 of 289 | 264 | 80 | 0 | failed: Table at decision 264 |
| 999 | 263 of 263 | 263 | 179 | 0 | ok |

## Why games failed

- **138 games** (Options): options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]. Games 0, 3, 4, 5, 7, 15, ....
- **131 games** (Table): table: effect.targets [PlayerTurn_Action]. Games 6, 9, 13, 16, 22, 46, ....
- **37 games** (Reveals): reveals: the cards known in seat 0's hand differ. Games 30, 32, 140, 156, 162, 174, ....
- **32 games** (Reveals): reveals: the cards known in seat 1's hand differ. Games 19, 23, 49, 87, 89, 111, ....
- **30 games** (Table): table: effect.targets [Life_ActivateTrigger]. Games 66, 142, 189, 474, 502, 506, ....
- **10 games** (Table): table: players.trash [Life_ActivateTrigger]. Games 122, 388, 517, 543, 706, 749, ....
- **10 games** (Table): table: shown.sick (OP09-051) [PlayerTurn_Action]. Games 164, 190, 195, 295, 296, 379, ....
- **9 games** (Gap): gap: the engine is at PlayerTurn_Action but the recording is at PlayerTurn_Action. Games 88, 283, 294, 362, 442, 503, ....
- **2 games** (Table): table: shown.sick (ST25-005) [PlayerTurn_Action]. Games 207, 279.
- **1 game** (Gap): gap: the engine is at GameOver but the recording is at PlayerTurn_Action. Games 498.
- **1 game** (Options): options: only the recording has pick the waiting effect of ST25-003 [PlayerTurn_Action]. Games 220.
- **1 game** (Table): table: shown.sick (OP09-056) [PlayerTurn_Action]. Games 25.
- **1 game** (Table): table: shown.sick (OP17-046) [Attack_WaitOnBlocker]. Games 308.
- **1 game** (Table): table: shown.sick (ST25-001) [PlayerTurn_Action]. Games 332.

## First difference in each failed game

### Game 0 (recordings/0.json.gz)

Decision 68 (sim step 68), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 190 `{"card":190,"kind":"click"}` |
|  | pick card 380 `{"card":380,"kind":"click"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |
|  | pick card 60 `{"card":60,"kind":"click"}` |
|  | pick card 250 `{"card":250,"kind":"click"}` |
|  | pick card 410 `{"card":410,"kind":"click"}` |
|  | pick card 450 `{"card":450,"kind":"click"}` |

### Game 3 (recordings/3.json.gz)

Decision 146 (sim step 146), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -370 `{"card":-370,"kind":"click"}` |
|  | pick card -140 `{"card":-140,"kind":"click"}` |
|  | pick card -180 `{"card":-180,"kind":"click"}` |
|  | pick card -70 `{"card":-70,"kind":"click"}` |
|  | pick card -410 `{"card":-410,"kind":"click"}` |
|  | pick card -490 `{"card":-490,"kind":"click"}` |

### Game 4 (recordings/4.json.gz)

Decision 121 (sim step 121), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 280 `{"card":280,"kind":"click"}` |
|  | pick card 330 `{"card":330,"kind":"click"}` |
|  | pick card 220 `{"card":220,"kind":"click"}` |
|  | pick card 400 `{"card":400,"kind":"click"}` |
|  | pick card 290 `{"card":290,"kind":"click"}` |
|  | pick card 60 `{"card":60,"kind":"click"}` |

### Game 5 (recordings/5.json.gz)

Decision 79 (sim step 79), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -110 `{"card":-110,"kind":"click"}` |
|  | pick card -180 `{"card":-180,"kind":"click"}` |
|  | pick card -240 `{"card":-240,"kind":"click"}` |
|  | pick card -300 `{"card":-300,"kind":"click"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -460 `{"card":-460,"kind":"click"}` |
|  | pick card -470 `{"card":-470,"kind":"click"}` |

### Game 6 (recordings/6.json.gz)

Decision 181 (sim step 181), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-160]` | `[]` |

### Game 7 (recordings/7.json.gz)

Decision 114 (sim step 114), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -410 `{"card":-410,"kind":"click"}` |
|  | pick card -10 `{"card":-10,"kind":"click"}` |
|  | pick card -20 `{"card":-20,"kind":"click"}` |
|  | pick card -30 `{"card":-30,"kind":"click"}` |

### Game 9 (recordings/9.json.gz)

Decision 169 (sim step 169), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[20]` | `[]` |

### Game 13 (recordings/13.json.gz)

Decision 28 (sim step 28), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[160]` | `[]` |

### Game 15 (recordings/15.json.gz)

Decision 126 (sim step 126), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -400 `{"card":-400,"kind":"click"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -310 `{"card":-310,"kind":"click"}` |
|  | pick card -420 `{"card":-420,"kind":"click"}` |
|  | pick card -470 `{"card":-470,"kind":"click"}` |

### Game 16 (recordings/16.json.gz)

Decision 83 (sim step 83), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[120,100]` | `[]` |

### Game 19 (recordings/19.json.gz)

Decision 119 (sim step 119), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"EB05-028":1}` |

### Game 20 (recordings/20.json.gz)

Decision 170 (sim step 170), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 190 `{"card":190,"kind":"click"}` |
|  | pick card 60 `{"card":60,"kind":"click"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |
|  | pick card 320 `{"card":320,"kind":"click"}` |

### Game 22 (recordings/22.json.gz)

Decision 153 (sim step 153), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-100]` | `[]` |

### Game 23 (recordings/23.json.gz)

Decision 19 (sim step 19), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-118":1}` |

### Game 25 (recordings/25.json.gz)

Decision 210 (sim step 210), Table: table: shown.sick (OP09-056) [PlayerTurn_Action]

shown[3].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":1,"don":0,"face_up":true,"id":"OP09-056","power":2000,"rested":false,"sick":true,"silenced":false,"uid":30}` | `{"cost":1,"don":0,"face_up":true,"id":"OP09-056","power":2000,"rested":false,"sick":false,"silenced":false,"uid":30}` |

### Game 30 (recordings/30.json.gz)

Decision 44 (sim step 44), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-048":1}` |

### Game 32 (recordings/32.json.gz)

Decision 244 (sim step 244), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-055":1}` |

### Game 40 (recordings/40.json.gz)

Decision 155 (sim step 155), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |
|  | pick card 190 `{"card":190,"kind":"click"}` |

### Game 41 (recordings/41.json.gz)

Decision 21 (sim step 21), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -410 `{"card":-410,"kind":"click"}` |
|  | pick card -190 `{"card":-190,"kind":"click"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |
|  | pick card -310 `{"card":-310,"kind":"click"}` |
|  | pick card -120 `{"card":-120,"kind":"click"}` |
|  | pick card -240 `{"card":-240,"kind":"click"}` |
|  | pick card -80 `{"card":-80,"kind":"click"}` |

### Game 43 (recordings/43.json.gz)

Decision 89 (sim step 89), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |
|  | pick card -190 `{"card":-190,"kind":"click"}` |
|  | pick card -400 `{"card":-400,"kind":"click"}` |
|  | pick card -130 `{"card":-130,"kind":"click"}` |
|  | pick card -340 `{"card":-340,"kind":"click"}` |
|  | pick card -120 `{"card":-120,"kind":"click"}` |
|  | pick card -140 `{"card":-140,"kind":"click"}` |
|  | pick card -260 `{"card":-260,"kind":"click"}` |

### Game 46 (recordings/46.json.gz)

Decision 44 (sim step 44), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[230]` | `[]` |

### Game 49 (recordings/49.json.gz)

Decision 105 (sim step 105), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-046":1}` | `{"OP08-051":1,"OP17-046":1}` |

### Game 51 (recordings/51.json.gz)

Decision 232 (sim step 232), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -320 `{"card":-320,"kind":"click"}` |
|  | pick card -120 `{"card":-120,"kind":"click"}` |

### Game 52 (recordings/52.json.gz)

Decision 58 (sim step 58), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[190,90]` | `[]` |

### Game 53 (recordings/53.json.gz)

Decision 37 (sim step 37), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-150]` | `[]` |

### Game 54 (recordings/54.json.gz)

Decision 126 (sim step 126), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 370 `{"card":370,"kind":"click"}` |
|  | pick card 120 `{"card":120,"kind":"click"}` |
|  | pick card 290 `{"card":290,"kind":"click"}` |
|  | pick card 330 `{"card":330,"kind":"click"}` |
|  | pick card 100 `{"card":100,"kind":"click"}` |

### Game 55 (recordings/55.json.gz)

Decision 223 (sim step 223), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -400 `{"card":-400,"kind":"click"}` |
|  | pick card -180 `{"card":-180,"kind":"click"}` |
|  | pick card -140 `{"card":-140,"kind":"click"}` |
|  | pick card -170 `{"card":-170,"kind":"click"}` |
|  | pick card -490 `{"card":-490,"kind":"click"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |
|  | pick card -430 `{"card":-430,"kind":"click"}` |
|  | pick card -230 `{"card":-230,"kind":"click"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |

### Game 56 (recordings/56.json.gz)

Decision 57 (sim step 57), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 250 `{"card":250,"kind":"click"}` |
|  | pick card 410 `{"card":410,"kind":"click"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |
|  | pick card 10 `{"card":10,"kind":"click"}` |
|  | pick card 40 `{"card":40,"kind":"click"}` |

### Game 57 (recordings/57.json.gz)

Decision 77 (sim step 77), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[10]` | `[]` |

### Game 59 (recordings/59.json.gz)

Decision 153 (sim step 153), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-10]` | `[]` |

### Game 61 (recordings/61.json.gz)

Decision 133 (sim step 133), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-30]` | `[]` |

### Game 63 (recordings/63.json.gz)

Decision 69 (sim step 69), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -410 `{"card":-410,"kind":"click"}` |
|  | pick card -20 `{"card":-20,"kind":"click"}` |
|  | pick card -190 `{"card":-190,"kind":"click"}` |
|  | pick card -200 `{"card":-200,"kind":"click"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |

### Game 64 (recordings/64.json.gz)

Decision 46 (sim step 46), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-30]` | `[]` |

### Game 66 (recordings/66.json.gz)

Decision 137 (sim step 137), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[290]` | `[]` |

### Game 67 (recordings/67.json.gz)

Decision 85 (sim step 85), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[180]` | `[]` |

### Game 69 (recordings/69.json.gz)

Decision 159 (sim step 159), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-110]` | `[]` |

### Game 72 (recordings/72.json.gz)

Decision 100 (sim step 100), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[50]` | `[]` |

### Game 82 (recordings/82.json.gz)

Decision 95 (sim step 95), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 420 `{"card":420,"kind":"click"}` |
|  | pick card 400 `{"card":400,"kind":"click"}` |
|  | pick card 50 `{"card":50,"kind":"click"}` |
|  | pick card 160 `{"card":160,"kind":"click"}` |
|  | pick card 170 `{"card":170,"kind":"click"}` |

### Game 84 (recordings/84.json.gz)

Decision 81 (sim step 81), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-180]` | `[]` |

### Game 86 (recordings/86.json.gz)

Decision 205 (sim step 205), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-230]` | `[]` |

### Game 87 (recordings/87.json.gz)

Decision 62 (sim step 62), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-118":1}` |

### Game 88 (recordings/88.json.gz)

Decision 218 (sim step 218), Gap: gap: the engine is at PlayerTurn_Action but the recording is at PlayerTurn_Action

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"actor":0,"phase":"PlayerTurn_Action"}` | `{"actor":1,"phase":"PlayerTurn_Action"}` |

### Game 89 (recordings/89.json.gz)

Decision 42 (sim step 42), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-045":1}` |

### Game 91 (recordings/91.json.gz)

Decision 101 (sim step 101), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -100 `{"card":-100,"kind":"click"}` |
|  | pick card -310 `{"card":-310,"kind":"click"}` |
|  | pick card -230 `{"card":-230,"kind":"click"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |
|  | pick card -260 `{"card":-260,"kind":"click"}` |
|  | pick card -380 `{"card":-380,"kind":"click"}` |
|  | pick card -330 `{"card":-330,"kind":"click"}` |
|  | pick card -400 `{"card":-400,"kind":"click"}` |

### Game 92 (recordings/92.json.gz)

Decision 83 (sim step 83), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 340 `{"card":340,"kind":"click"}` |
|  | pick card 310 `{"card":310,"kind":"click"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |
|  | pick card 270 `{"card":270,"kind":"click"}` |

### Game 94 (recordings/94.json.gz)

Decision 176 (sim step 176), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |
|  | pick card 330 `{"card":330,"kind":"click"}` |
|  | pick card 340 `{"card":340,"kind":"click"}` |
|  | pick card 240 `{"card":240,"kind":"click"}` |
|  | pick card 480 `{"card":480,"kind":"click"}` |
|  | pick card 130 `{"card":130,"kind":"click"}` |

### Game 96 (recordings/96.json.gz)

Decision 121 (sim step 121), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 390 `{"card":390,"kind":"click"}` |
|  | pick card 310 `{"card":310,"kind":"click"}` |
|  | pick card 240 `{"card":240,"kind":"click"}` |
|  | pick card 420 `{"card":420,"kind":"click"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |
|  | pick card 150 `{"card":150,"kind":"click"}` |
|  | pick card 400 `{"card":400,"kind":"click"}` |

### Game 98 (recordings/98.json.gz)

Decision 125 (sim step 125), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[340]` | `[]` |

### Game 99 (recordings/99.json.gz)

Decision 175 (sim step 175), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -100 `{"card":-100,"kind":"click"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |

### Game 100 (recordings/100.json.gz)

Decision 75 (sim step 75), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 280 `{"card":280,"kind":"click"}` |
|  | pick card 80 `{"card":80,"kind":"click"}` |
|  | pick card 290 `{"card":290,"kind":"click"}` |
|  | pick card 260 `{"card":260,"kind":"click"}` |
|  | pick card 20 `{"card":20,"kind":"click"}` |

### Game 105 (recordings/105.json.gz)

Decision 119 (sim step 119), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[40]` | `[]` |

### Game 107 (recordings/107.json.gz)

Decision 248 (sim step 248), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -410 `{"card":-410,"kind":"click"}` |
|  | pick card -170 `{"card":-170,"kind":"click"}` |
|  | pick card -390 `{"card":-390,"kind":"click"}` |
|  | pick card -460 `{"card":-460,"kind":"click"}` |

### Game 108 (recordings/108.json.gz)

Decision 66 (sim step 66), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 250 `{"card":250,"kind":"click"}` |
|  | pick card 420 `{"card":420,"kind":"click"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |
|  | pick card 490 `{"card":490,"kind":"click"}` |
|  | pick card 210 `{"card":210,"kind":"click"}` |

### Game 110 (recordings/110.json.gz)

Decision 127 (sim step 127), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 100 `{"card":100,"kind":"click"}` |
|  | pick card 200 `{"card":200,"kind":"click"}` |
|  | pick card 410 `{"card":410,"kind":"click"}` |
|  | pick card 70 `{"card":70,"kind":"click"}` |

### Game 111 (recordings/111.json.gz)

Decision 196 (sim step 196), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-046":1}` |

### Game 114 (recordings/114.json.gz)

Decision 84 (sim step 84), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[60,220]` | `[]` |

### Game 117 (recordings/117.json.gz)

Decision 61 (sim step 61), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -320 `{"card":-320,"kind":"click"}` |
|  | pick card -240 `{"card":-240,"kind":"click"}` |
|  | pick card -210 `{"card":-210,"kind":"click"}` |
|  | pick card -10 `{"card":-10,"kind":"click"}` |
|  | pick card -50 `{"card":-50,"kind":"click"}` |
|  | pick card -200 `{"card":-200,"kind":"click"}` |

### Game 118 (recordings/118.json.gz)

Decision 98 (sim step 98), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-120]` | `[]` |

### Game 119 (recordings/119.json.gz)

Decision 175 (sim step 175), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[190]` | `[]` |

### Game 121 (recordings/121.json.gz)

Decision 192 (sim step 192), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -130 `{"card":-130,"kind":"click"}` |
|  | pick card -490 `{"card":-490,"kind":"click"}` |
|  | pick card -280 `{"card":-280,"kind":"click"}` |
|  | pick card -180 `{"card":-180,"kind":"click"}` |
|  | pick card -270 `{"card":-270,"kind":"click"}` |
|  | pick card -380 `{"card":-380,"kind":"click"}` |

### Game 122 (recordings/122.json.gz)

Decision 159 (sim step 159), Table: table: players.trash [Life_ActivateTrigger]

players[1].trash differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[{"cost":4,"don":0,"face_up":true,"id":"OP16-056","power":5000,"rested":false,"sick":false,"silenced":false,"uid":-60},{"cost":7,"don":0,"face_up":true,"id":"P-084","power":8000,"rested":false,"sick":false,"silenced":false,"uid":-320},{"cost":8,"don":0,"face_up":true,"id":"ST25-003","power":7000,"rested":false,"sick":false,"silenced":false,"uid":-350},{"cost":4,"don":0,"face_up":true,"id":"OP16-05...` | `[{"cost":4,"don":0,"face_up":true,"id":"OP16-056","power":5000,"rested":false,"sick":false,"silenced":false,"uid":-60},{"cost":7,"don":0,"face_up":true,"id":"P-084","power":8000,"rested":false,"sick":false,"silenced":false,"uid":-320},{"cost":8,"don":0,"face_up":true,"id":"ST25-003","power":7000,"rested":false,"sick":false,"silenced":false,"uid":-350},{"cost":4,"don":0,"face_up":true,"id":"OP16-05...` |

### Game 123 (recordings/123.json.gz)

Decision 125 (sim step 125), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -420 `{"card":-420,"kind":"click"}` |
|  | pick card -60 `{"card":-60,"kind":"click"}` |
|  | pick card -440 `{"card":-440,"kind":"click"}` |

### Game 128 (recordings/128.json.gz)

Decision 75 (sim step 75), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 230 `{"card":230,"kind":"click"}` |
|  | pick card 220 `{"card":220,"kind":"click"}` |
|  | pick card 260 `{"card":260,"kind":"click"}` |
|  | pick card 340 `{"card":340,"kind":"click"}` |
|  | pick card 150 `{"card":150,"kind":"click"}` |
|  | pick card 210 `{"card":210,"kind":"click"}` |
|  | pick card 240 `{"card":240,"kind":"click"}` |
|  | pick card 100 `{"card":100,"kind":"click"}` |
|  | pick card 320 `{"card":320,"kind":"click"}` |

### Game 130 (recordings/130.json.gz)

Decision 23 (sim step 23), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 310 `{"card":310,"kind":"click"}` |
|  | pick card 40 `{"card":40,"kind":"click"}` |
|  | pick card 420 `{"card":420,"kind":"click"}` |
|  | pick card 300 `{"card":300,"kind":"click"}` |
|  | pick card 330 `{"card":330,"kind":"click"}` |

### Game 132 (recordings/132.json.gz)

Decision 130 (sim step 130), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"P-084":1}` | `{"OP09-057":1,"P-084":1}` |

### Game 137 (recordings/137.json.gz)

Decision 22 (sim step 22), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP08-051":1}` |

### Game 139 (recordings/139.json.gz)

Decision 111 (sim step 111), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -240 `{"card":-240,"kind":"click"}` |
|  | pick card -320 `{"card":-320,"kind":"click"}` |
|  | pick card -200 `{"card":-200,"kind":"click"}` |

### Game 140 (recordings/140.json.gz)

Decision 79 (sim step 79), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-048":1}` | `{"OP08-051":1,"OP17-048":1}` |

### Game 141 (recordings/141.json.gz)

Decision 49 (sim step 49), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-70,-100]` | `[]` |

### Game 142 (recordings/142.json.gz)

Decision 93 (sim step 93), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[290]` | `[]` |

### Game 143 (recordings/143.json.gz)

Decision 80 (sim step 80), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-20]` | `[]` |

### Game 147 (recordings/147.json.gz)

Decision 29 (sim step 29), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-118":1}` |

### Game 149 (recordings/149.json.gz)

Decision 207 (sim step 207), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-045":1}` |

### Game 152 (recordings/152.json.gz)

Decision 180 (sim step 180), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[200]` | `[]` |

### Game 156 (recordings/156.json.gz)

Decision 81 (sim step 81), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-118":1}` |

### Game 158 (recordings/158.json.gz)

Decision 93 (sim step 93), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 190 `{"card":190,"kind":"click"}` |
|  | pick card 130 `{"card":130,"kind":"click"}` |
|  | pick card 270 `{"card":270,"kind":"click"}` |

### Game 162 (recordings/162.json.gz)

Decision 82 (sim step 82), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-046":1}` |

### Game 164 (recordings/164.json.gz)

Decision 297 (sim step 297), Table: table: shown.sick (OP09-051) [PlayerTurn_Action]

shown[1].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":true,"silenced":false,"uid":-430}` | `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":false,"silenced":false,"uid":-430}` |

### Game 167 (recordings/167.json.gz)

Decision 60 (sim step 60), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-20,-310]` | `[]` |

### Game 173 (recordings/173.json.gz)

Decision 106 (sim step 106), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-046":1}` |

### Game 174 (recordings/174.json.gz)

Decision 83 (sim step 83), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-050":1}` |

### Game 180 (recordings/180.json.gz)

Decision 163 (sim step 163), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[90]` | `[]` |

### Game 181 (recordings/181.json.gz)

Decision 71 (sim step 71), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-160]` | `[]` |

### Game 187 (recordings/187.json.gz)

Decision 48 (sim step 48), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[130]` | `[]` |

### Game 189 (recordings/189.json.gz)

Decision 46 (sim step 46), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-140]` | `[]` |

### Game 190 (recordings/190.json.gz)

Decision 243 (sim step 243), Table: table: shown.sick (OP09-051) [PlayerTurn_Action]

shown[2].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":true,"silenced":false,"uid":-430}` | `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":false,"silenced":false,"uid":-430}` |

### Game 194 (recordings/194.json.gz)

Decision 110 (sim step 110), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[50]` | `[]` |

### Game 195 (recordings/195.json.gz)

Decision 253 (sim step 253), Table: table: shown.sick (OP09-051) [PlayerTurn_Action]

shown[0].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":true,"silenced":false,"uid":420}` | `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":false,"silenced":false,"uid":420}` |

### Game 197 (recordings/197.json.gz)

Decision 104 (sim step 104), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[20]` | `[]` |

### Game 203 (recordings/203.json.gz)

Decision 46 (sim step 46), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -220 `{"card":-220,"kind":"click"}` |
|  | pick card -120 `{"card":-120,"kind":"click"}` |
|  | pick card -20 `{"card":-20,"kind":"click"}` |
|  | pick card -230 `{"card":-230,"kind":"click"}` |

### Game 205 (recordings/205.json.gz)

Decision 109 (sim step 109), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -100 `{"card":-100,"kind":"click"}` |
|  | pick card -240 `{"card":-240,"kind":"click"}` |
|  | pick card -120 `{"card":-120,"kind":"click"}` |

### Game 207 (recordings/207.json.gz)

Decision 279 (sim step 279), Table: table: shown.sick (ST25-005) [PlayerTurn_Action]

shown[0].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":4,"don":0,"face_up":true,"id":"ST25-005","power":1000,"rested":false,"sick":true,"silenced":false,"uid":190}` | `{"cost":4,"don":0,"face_up":true,"id":"ST25-005","power":1000,"rested":false,"sick":false,"silenced":false,"uid":190}` |

### Game 212 (recordings/212.json.gz)

Decision 259 (sim step 259), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-140]` | `[]` |

### Game 215 (recordings/215.json.gz)

Decision 74 (sim step 74), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -390 `{"card":-390,"kind":"click"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |
|  | pick card -200 `{"card":-200,"kind":"click"}` |
|  | pick card -50 `{"card":-50,"kind":"click"}` |
|  | pick card -340 `{"card":-340,"kind":"click"}` |
|  | pick card -300 `{"card":-300,"kind":"click"}` |
|  | pick card -140 `{"card":-140,"kind":"click"}` |
|  | pick card -120 `{"card":-120,"kind":"click"}` |

### Game 219 (recordings/219.json.gz)

Decision 66 (sim step 66), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-70]` | `[]` |

### Game 220 (recordings/220.json.gz)

Decision 70 (sim step 70), Options: options: only the recording has pick the waiting effect of ST25-003 [PlayerTurn_Action]

the recording offers pick the waiting effect of ST25-003 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -500 `{"card":-500,"kind":"click"}` |
|  | pick card -170 `{"card":-170,"kind":"click"}` |
|  | pick card -430 `{"card":-430,"kind":"click"}` |
|  | pick card -40 `{"card":-40,"kind":"click"}` |
|  | pick card -280 `{"card":-280,"kind":"click"}` |
|  | pick card -300 `{"card":-300,"kind":"click"}` |
|  | pick card -220 `{"card":-220,"kind":"click"}` |
|  | pick card -370 `{"card":-370,"kind":"click"}` |

### Game 221 (recordings/221.json.gz)

Decision 92 (sim step 92), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-30]` | `[]` |

### Game 229 (recordings/229.json.gz)

Decision 172 (sim step 172), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |
|  | pick card -220 `{"card":-220,"kind":"click"}` |
|  | pick card -340 `{"card":-340,"kind":"click"}` |
|  | pick card -50 `{"card":-50,"kind":"click"}` |
|  | pick card -100 `{"card":-100,"kind":"click"}` |
|  | pick card -80 `{"card":-80,"kind":"click"}` |

### Game 235 (recordings/235.json.gz)

Decision 55 (sim step 55), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -120 `{"card":-120,"kind":"click"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |
|  | pick card -370 `{"card":-370,"kind":"click"}` |
|  | pick card -70 `{"card":-70,"kind":"click"}` |
|  | pick card -400 `{"card":-400,"kind":"click"}` |
|  | pick card -320 `{"card":-320,"kind":"click"}` |

### Game 236 (recordings/236.json.gz)

Decision 69 (sim step 69), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[100,110]` | `[]` |

### Game 238 (recordings/238.json.gz)

Decision 300 (sim step 300), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 70 `{"card":70,"kind":"click"}` |
|  | pick card 220 `{"card":220,"kind":"click"}` |
|  | pick card 140 `{"card":140,"kind":"click"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |
|  | pick card 210 `{"card":210,"kind":"click"}` |

### Game 239 (recordings/239.json.gz)

Decision 137 (sim step 137), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -260 `{"card":-260,"kind":"click"}` |
|  | pick card -280 `{"card":-280,"kind":"click"}` |
|  | pick card -40 `{"card":-40,"kind":"click"}` |
|  | pick card -30 `{"card":-30,"kind":"click"}` |

### Game 240 (recordings/240.json.gz)

Decision 198 (sim step 198), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[140,110]` | `[]` |

### Game 241 (recordings/241.json.gz)

Decision 83 (sim step 83), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -400 `{"card":-400,"kind":"click"}` |
|  | pick card -410 `{"card":-410,"kind":"click"}` |

### Game 244 (recordings/244.json.gz)

Decision 85 (sim step 85), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[260]` | `[]` |

### Game 247 (recordings/247.json.gz)

Decision 37 (sim step 37), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-90]` | `[]` |

### Game 250 (recordings/250.json.gz)

Decision 101 (sim step 101), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-048":1}` |

### Game 251 (recordings/251.json.gz)

Decision 116 (sim step 116), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[20]` | `[]` |

### Game 255 (recordings/255.json.gz)

Decision 92 (sim step 92), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-170]` | `[]` |

### Game 256 (recordings/256.json.gz)

Decision 145 (sim step 145), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-100]` | `[]` |

### Game 259 (recordings/259.json.gz)

Decision 118 (sim step 118), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -120 `{"card":-120,"kind":"click"}` |
|  | pick card -240 `{"card":-240,"kind":"click"}` |
|  | pick card -340 `{"card":-340,"kind":"click"}` |
|  | pick card -380 `{"card":-380,"kind":"click"}` |
|  | pick card -370 `{"card":-370,"kind":"click"}` |
|  | pick card -280 `{"card":-280,"kind":"click"}` |
|  | pick card -50 `{"card":-50,"kind":"click"}` |
|  | pick card -40 `{"card":-40,"kind":"click"}` |
|  | pick card -110 `{"card":-110,"kind":"click"}` |
|  | pick card -410 `{"card":-410,"kind":"click"}` |
|  | pick card -130 `{"card":-130,"kind":"click"}` |

### Game 262 (recordings/262.json.gz)

Decision 151 (sim step 151), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[60]` | `[]` |

### Game 263 (recordings/263.json.gz)

Decision 79 (sim step 79), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -310 `{"card":-310,"kind":"click"}` |
|  | pick card -50 `{"card":-50,"kind":"click"}` |
|  | pick card -370 `{"card":-370,"kind":"click"}` |
|  | pick card -420 `{"card":-420,"kind":"click"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |
|  | pick card -260 `{"card":-260,"kind":"click"}` |
|  | pick card -200 `{"card":-200,"kind":"click"}` |
|  | pick card -150 `{"card":-150,"kind":"click"}` |
|  | pick card -340 `{"card":-340,"kind":"click"}` |

### Game 264 (recordings/264.json.gz)

Decision 281 (sim step 281), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-90]` | `[]` |

### Game 265 (recordings/265.json.gz)

Decision 101 (sim step 101), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[130]` | `[]` |

### Game 268 (recordings/268.json.gz)

Decision 185 (sim step 185), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[60,50]` | `[]` |

### Game 269 (recordings/269.json.gz)

Decision 76 (sim step 76), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-20]` | `[]` |

### Game 271 (recordings/271.json.gz)

Decision 113 (sim step 113), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-70]` | `[]` |

### Game 272 (recordings/272.json.gz)

Decision 220 (sim step 220), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 280 `{"card":280,"kind":"click"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |
|  | pick card 320 `{"card":320,"kind":"click"}` |
|  | pick card 250 `{"card":250,"kind":"click"}` |
|  | pick card 430 `{"card":430,"kind":"click"}` |
|  | pick card 160 `{"card":160,"kind":"click"}` |
|  | pick card 200 `{"card":200,"kind":"click"}` |
|  | pick card 370 `{"card":370,"kind":"click"}` |

### Game 273 (recordings/273.json.gz)

Decision 74 (sim step 74), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -390 `{"card":-390,"kind":"click"}` |
|  | pick card -190 `{"card":-190,"kind":"click"}` |
|  | pick card -370 `{"card":-370,"kind":"click"}` |
|  | pick card -80 `{"card":-80,"kind":"click"}` |
|  | pick card -270 `{"card":-270,"kind":"click"}` |
|  | pick card -500 `{"card":-500,"kind":"click"}` |

### Game 275 (recordings/275.json.gz)

Decision 150 (sim step 150), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[20]` | `[]` |

### Game 278 (recordings/278.json.gz)

Decision 59 (sim step 59), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-048":1}` |

### Game 279 (recordings/279.json.gz)

Decision 204 (sim step 204), Table: table: shown.sick (ST25-005) [PlayerTurn_Action]

shown[3].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":4,"don":0,"face_up":true,"id":"ST25-005","power":1000,"rested":false,"sick":true,"silenced":false,"uid":170}` | `{"cost":4,"don":0,"face_up":true,"id":"ST25-005","power":1000,"rested":false,"sick":false,"silenced":false,"uid":170}` |

### Game 281 (recordings/281.json.gz)

Decision 209 (sim step 209), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-290]` | `[]` |

### Game 282 (recordings/282.json.gz)

Decision 118 (sim step 118), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[80]` | `[]` |

### Game 283 (recordings/283.json.gz)

Decision 178 (sim step 178), Gap: gap: the engine is at PlayerTurn_Action but the recording is at PlayerTurn_Action

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"actor":1,"phase":"PlayerTurn_Action"}` | `{"actor":0,"phase":"PlayerTurn_Action"}` |

### Game 287 (recordings/287.json.gz)

Decision 68 (sim step 68), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-70]` | `[]` |

### Game 288 (recordings/288.json.gz)

Decision 142 (sim step 142), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |
|  | pick card 210 `{"card":210,"kind":"click"}` |
|  | pick card 340 `{"card":340,"kind":"click"}` |
|  | pick card 20 `{"card":20,"kind":"click"}` |
|  | pick card 130 `{"card":130,"kind":"click"}` |

### Game 291 (recordings/291.json.gz)

Decision 147 (sim step 147), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -260 `{"card":-260,"kind":"click"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |

### Game 294 (recordings/294.json.gz)

Decision 160 (sim step 160), Gap: gap: the engine is at PlayerTurn_Action but the recording is at PlayerTurn_Action

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"actor":0,"phase":"PlayerTurn_Action"}` | `{"actor":1,"phase":"PlayerTurn_Action"}` |

### Game 295 (recordings/295.json.gz)

Decision 242 (sim step 242), Table: table: shown.sick (OP09-051) [PlayerTurn_Action]

shown[1].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":true,"silenced":false,"uid":410}` | `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":false,"silenced":false,"uid":410}` |

### Game 296 (recordings/296.json.gz)

Decision 282 (sim step 282), Table: table: shown.sick (OP09-051) [PlayerTurn_Action]

shown[1].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":true,"silenced":false,"uid":-410}` | `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":false,"silenced":false,"uid":-410}` |

### Game 308 (recordings/308.json.gz)

Decision 239 (sim step 239), Table: table: shown.sick (OP17-046) [Attack_WaitOnBlocker]

shown[0].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":4,"don":0,"face_up":true,"id":"OP17-046","power":1000,"rested":false,"sick":true,"silenced":false,"uid":200}` | `{"cost":4,"don":0,"face_up":true,"id":"OP17-046","power":1000,"rested":false,"sick":false,"silenced":false,"uid":200}` |

### Game 310 (recordings/310.json.gz)

Decision 135 (sim step 135), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 350 `{"card":350,"kind":"click"}` |
|  | pick card 170 `{"card":170,"kind":"click"}` |
|  | pick card 490 `{"card":490,"kind":"click"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |
|  | pick card 310 `{"card":310,"kind":"click"}` |
|  | pick card 270 `{"card":270,"kind":"click"}` |
|  | pick card 380 `{"card":380,"kind":"click"}` |
|  | pick card 460 `{"card":460,"kind":"click"}` |

### Game 311 (recordings/311.json.gz)

Decision 98 (sim step 98), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[140]` | `[]` |

### Game 312 (recordings/312.json.gz)

Decision 139 (sim step 139), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[130,60]` | `[]` |

### Game 314 (recordings/314.json.gz)

Decision 123 (sim step 123), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 350 `{"card":350,"kind":"click"}` |
|  | pick card 380 `{"card":380,"kind":"click"}` |
|  | pick card 340 `{"card":340,"kind":"click"}` |
|  | pick card 410 `{"card":410,"kind":"click"}` |
|  | pick card 240 `{"card":240,"kind":"click"}` |
|  | pick card 460 `{"card":460,"kind":"click"}` |
|  | pick card 400 `{"card":400,"kind":"click"}` |

### Game 315 (recordings/315.json.gz)

Decision 132 (sim step 132), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[120]` | `[]` |

### Game 316 (recordings/316.json.gz)

Decision 118 (sim step 118), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[160]` | `[]` |

### Game 317 (recordings/317.json.gz)

Decision 83 (sim step 83), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -210 `{"card":-210,"kind":"click"}` |
|  | pick card -420 `{"card":-420,"kind":"click"}` |
|  | pick card -30 `{"card":-30,"kind":"click"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -330 `{"card":-330,"kind":"click"}` |
|  | pick card -250 `{"card":-250,"kind":"click"}` |
|  | pick card -130 `{"card":-130,"kind":"click"}` |
|  | pick card -400 `{"card":-400,"kind":"click"}` |
|  | pick card -260 `{"card":-260,"kind":"click"}` |
|  | pick card -60 `{"card":-60,"kind":"click"}` |

### Game 321 (recordings/321.json.gz)

Decision 154 (sim step 154), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -370 `{"card":-370,"kind":"click"}` |
|  | pick card -380 `{"card":-380,"kind":"click"}` |
|  | pick card -140 `{"card":-140,"kind":"click"}` |
|  | pick card -20 `{"card":-20,"kind":"click"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -430 `{"card":-430,"kind":"click"}` |
|  | pick card -60 `{"card":-60,"kind":"click"}` |
|  | pick card -490 `{"card":-490,"kind":"click"}` |

### Game 322 (recordings/322.json.gz)

Decision 73 (sim step 73), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 110 `{"card":110,"kind":"click"}` |
|  | pick card 120 `{"card":120,"kind":"click"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |
|  | pick card 310 `{"card":310,"kind":"click"}` |
|  | pick card 50 `{"card":50,"kind":"click"}` |

### Game 327 (recordings/327.json.gz)

Decision 147 (sim step 147), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -120 `{"card":-120,"kind":"click"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |
|  | pick card -300 `{"card":-300,"kind":"click"}` |
|  | pick card -370 `{"card":-370,"kind":"click"}` |
|  | pick card -330 `{"card":-330,"kind":"click"}` |
|  | pick card -170 `{"card":-170,"kind":"click"}` |

### Game 329 (recordings/329.json.gz)

Decision 114 (sim step 114), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-90]` | `[]` |

### Game 331 (recordings/331.json.gz)

Decision 124 (sim step 124), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-044":1}` | `{"OP17-040":1,"OP17-044":1}` |

### Game 332 (recordings/332.json.gz)

Decision 189 (sim step 189), Table: table: shown.sick (ST25-001) [PlayerTurn_Action]

shown[1].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":4,"don":0,"face_up":true,"id":"ST25-001","power":5000,"rested":false,"sick":true,"silenced":false,"uid":-100}` | `{"cost":4,"don":0,"face_up":true,"id":"ST25-001","power":5000,"rested":false,"sick":false,"silenced":false,"uid":-100}` |

### Game 334 (recordings/334.json.gz)

Decision 227 (sim step 227), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[160]` | `[]` |

### Game 336 (recordings/336.json.gz)

Decision 57 (sim step 57), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[40]` | `[]` |

### Game 337 (recordings/337.json.gz)

Decision 115 (sim step 115), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[10]` | `[]` |

### Game 338 (recordings/338.json.gz)

Decision 32 (sim step 32), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 350 `{"card":350,"kind":"click"}` |
|  | pick card 110 `{"card":110,"kind":"click"}` |
|  | pick card 300 `{"card":300,"kind":"click"}` |
|  | pick card 170 `{"card":170,"kind":"click"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |
|  | pick card 290 `{"card":290,"kind":"click"}` |

### Game 341 (recordings/341.json.gz)

Decision 106 (sim step 106), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-118":1}` |

### Game 345 (recordings/345.json.gz)

Decision 93 (sim step 93), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -170 `{"card":-170,"kind":"click"}` |
|  | pick card -330 `{"card":-330,"kind":"click"}` |
|  | pick card -420 `{"card":-420,"kind":"click"}` |
|  | pick card -140 `{"card":-140,"kind":"click"}` |
|  | pick card -200 `{"card":-200,"kind":"click"}` |
|  | pick card -490 `{"card":-490,"kind":"click"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |

### Game 351 (recordings/351.json.gz)

Decision 64 (sim step 64), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-160,-70]` | `[]` |

### Game 352 (recordings/352.json.gz)

Decision 127 (sim step 127), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 120 `{"card":120,"kind":"click"}` |
|  | pick card 400 `{"card":400,"kind":"click"}` |
|  | pick card 30 `{"card":30,"kind":"click"}` |
|  | pick card 160 `{"card":160,"kind":"click"}` |
|  | pick card 20 `{"card":20,"kind":"click"}` |

### Game 354 (recordings/354.json.gz)

Decision 188 (sim step 188), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 200 `{"card":200,"kind":"click"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |
|  | pick card 100 `{"card":100,"kind":"click"}` |
|  | pick card 70 `{"card":70,"kind":"click"}` |

### Game 356 (recordings/356.json.gz)

Decision 65 (sim step 65), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[150]` | `[]` |

### Game 357 (recordings/357.json.gz)

Decision 35 (sim step 35), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -150 `{"card":-150,"kind":"click"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -180 `{"card":-180,"kind":"click"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |
|  | pick card -450 `{"card":-450,"kind":"click"}` |
|  | pick card -100 `{"card":-100,"kind":"click"}` |
|  | pick card -120 `{"card":-120,"kind":"click"}` |
|  | pick card -420 `{"card":-420,"kind":"click"}` |
|  | pick card -380 `{"card":-380,"kind":"click"}` |
|  | pick card -140 `{"card":-140,"kind":"click"}` |

### Game 358 (recordings/358.json.gz)

Decision 63 (sim step 63), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 190 `{"card":190,"kind":"click"}` |
|  | pick card 410 `{"card":410,"kind":"click"}` |
|  | pick card 280 `{"card":280,"kind":"click"}` |
|  | pick card 240 `{"card":240,"kind":"click"}` |
|  | pick card 130 `{"card":130,"kind":"click"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |
|  | pick card 80 `{"card":80,"kind":"click"}` |
|  | pick card 450 `{"card":450,"kind":"click"}` |
|  | pick card 50 `{"card":50,"kind":"click"}` |

### Game 362 (recordings/362.json.gz)

Decision 149 (sim step 149), Gap: gap: the engine is at PlayerTurn_Action but the recording is at PlayerTurn_Action

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"actor":0,"phase":"PlayerTurn_Action"}` | `{"actor":1,"phase":"PlayerTurn_Action"}` |

### Game 366 (recordings/366.json.gz)

Decision 127 (sim step 127), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-20]` | `[]` |

### Game 367 (recordings/367.json.gz)

Decision 84 (sim step 84), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -240 `{"card":-240,"kind":"click"}` |
|  | pick card -160 `{"card":-160,"kind":"click"}` |
|  | pick card -100 `{"card":-100,"kind":"click"}` |
|  | pick card -200 `{"card":-200,"kind":"click"}` |
|  | pick card -380 `{"card":-380,"kind":"click"}` |

### Game 369 (recordings/369.json.gz)

Decision 135 (sim step 135), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-160]` | `[]` |

### Game 371 (recordings/371.json.gz)

Decision 178 (sim step 178), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-049":1}` |

### Game 372 (recordings/372.json.gz)

Decision 91 (sim step 91), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[230]` | `[]` |

### Game 374 (recordings/374.json.gz)

Decision 66 (sim step 66), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 400 `{"card":400,"kind":"click"}` |
|  | pick card 190 `{"card":190,"kind":"click"}` |
|  | pick card 140 `{"card":140,"kind":"click"}` |
|  | pick card 340 `{"card":340,"kind":"click"}` |
|  | pick card 170 `{"card":170,"kind":"click"}` |
|  | pick card 240 `{"card":240,"kind":"click"}` |
|  | pick card 230 `{"card":230,"kind":"click"}` |
|  | pick card 410 `{"card":410,"kind":"click"}` |

### Game 376 (recordings/376.json.gz)

Decision 199 (sim step 199), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 270 `{"card":270,"kind":"click"}` |
|  | pick card 490 `{"card":490,"kind":"click"}` |
|  | pick card 20 `{"card":20,"kind":"click"}` |
|  | pick card 450 `{"card":450,"kind":"click"}` |

### Game 379 (recordings/379.json.gz)

Decision 305 (sim step 305), Table: table: shown.sick (OP09-051) [PlayerTurn_Action]

shown[0].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":true,"silenced":false,"uid":440}` | `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":false,"silenced":false,"uid":440}` |

### Game 382 (recordings/382.json.gz)

Decision 92 (sim step 92), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 410 `{"card":410,"kind":"click"}` |
|  | pick card 350 `{"card":350,"kind":"click"}` |
|  | pick card 40 `{"card":40,"kind":"click"}` |
|  | pick card 390 `{"card":390,"kind":"click"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |
|  | pick card 300 `{"card":300,"kind":"click"}` |
|  | pick card 380 `{"card":380,"kind":"click"}` |
|  | pick card 30 `{"card":30,"kind":"click"}` |

### Game 383 (recordings/383.json.gz)

Decision 79 (sim step 79), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -280 `{"card":-280,"kind":"click"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |
|  | pick card -330 `{"card":-330,"kind":"click"}` |
|  | pick card -110 `{"card":-110,"kind":"click"}` |

### Game 384 (recordings/384.json.gz)

Decision 102 (sim step 102), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[30]` | `[]` |

### Game 386 (recordings/386.json.gz)

Decision 88 (sim step 88), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-049":1}` |

### Game 388 (recordings/388.json.gz)

Decision 306 (sim step 306), Table: table: players.trash [Life_ActivateTrigger]

players[1].trash differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[{"cost":1,"don":0,"face_up":true,"id":"OP09-057","power":0,"rested":false,"sick":false,"silenced":false,"uid":-450},{"cost":4,"don":0,"face_up":true,"id":"ST25-005","power":1000,"rested":false,"sick":false,"silenced":false,"uid":-190},{"cost":4,"don":0,"face_up":true,"id":"ST25-002","power":1000,"rested":false,"sick":false,"silenced":false,"uid":-130},{"cost":4,"don":0,"face_up":true,"id":"OP16-0...` | `[{"cost":1,"don":0,"face_up":true,"id":"OP09-057","power":0,"rested":false,"sick":false,"silenced":false,"uid":-450},{"cost":4,"don":0,"face_up":true,"id":"ST25-005","power":1000,"rested":false,"sick":false,"silenced":false,"uid":-190},{"cost":4,"don":0,"face_up":true,"id":"ST25-002","power":1000,"rested":false,"sick":false,"silenced":false,"uid":-130},{"cost":4,"don":0,"face_up":true,"id":"OP16-0...` |

### Game 392 (recordings/392.json.gz)

Decision 338 (sim step 338), Table: table: shown.sick (OP09-051) [PlayerTurn_Action]

shown[2].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":true,"silenced":false,"uid":-430}` | `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":false,"silenced":false,"uid":-430}` |

### Game 393 (recordings/393.json.gz)

Decision 203 (sim step 203), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-270,-100]` | `[]` |

### Game 398 (recordings/398.json.gz)

Decision 166 (sim step 166), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-150]` | `[]` |

### Game 399 (recordings/399.json.gz)

Decision 73 (sim step 73), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -50 `{"card":-50,"kind":"click"}` |
|  | pick card -260 `{"card":-260,"kind":"click"}` |
|  | pick card -420 `{"card":-420,"kind":"click"}` |
|  | pick card -410 `{"card":-410,"kind":"click"}` |
|  | pick card -20 `{"card":-20,"kind":"click"}` |

### Game 402 (recordings/402.json.gz)

Decision 118 (sim step 118), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-160]` | `[]` |

### Game 403 (recordings/403.json.gz)

Decision 76 (sim step 76), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -180 `{"card":-180,"kind":"click"}` |
|  | pick card -100 `{"card":-100,"kind":"click"}` |
|  | pick card -390 `{"card":-390,"kind":"click"}` |
|  | pick card -330 `{"card":-330,"kind":"click"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |

### Game 404 (recordings/404.json.gz)

Decision 237 (sim step 237), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-30]` | `[]` |

### Game 407 (recordings/407.json.gz)

Decision 85 (sim step 85), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -130 `{"card":-130,"kind":"click"}` |
|  | pick card -100 `{"card":-100,"kind":"click"}` |
|  | pick card -440 `{"card":-440,"kind":"click"}` |
|  | pick card -370 `{"card":-370,"kind":"click"}` |

### Game 408 (recordings/408.json.gz)

Decision 99 (sim step 99), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 410 `{"card":410,"kind":"click"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |
|  | pick card 150 `{"card":150,"kind":"click"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |
|  | pick card 130 `{"card":130,"kind":"click"}` |
|  | pick card 310 `{"card":310,"kind":"click"}` |
|  | pick card 190 `{"card":190,"kind":"click"}` |

### Game 410 (recordings/410.json.gz)

Decision 27 (sim step 27), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-056":1}` |

### Game 411 (recordings/411.json.gz)

Decision 98 (sim step 98), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -130 `{"card":-130,"kind":"click"}` |
|  | pick card -50 `{"card":-50,"kind":"click"}` |
|  | pick card -340 `{"card":-340,"kind":"click"}` |
|  | pick card -330 `{"card":-330,"kind":"click"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |

### Game 412 (recordings/412.json.gz)

Decision 82 (sim step 82), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-046":1}` | `{"OP17-046":1,"OP17-055":1}` |

### Game 415 (recordings/415.json.gz)

Decision 70 (sim step 70), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-70]` | `[]` |

### Game 416 (recordings/416.json.gz)

Decision 106 (sim step 106), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-049":1}` |

### Game 418 (recordings/418.json.gz)

Decision 196 (sim step 196), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[330,120]` | `[]` |

### Game 420 (recordings/420.json.gz)

Decision 172 (sim step 172), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[150]` | `[]` |

### Game 424 (recordings/424.json.gz)

Decision 130 (sim step 130), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 350 `{"card":350,"kind":"click"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |
|  | pick card 320 `{"card":320,"kind":"click"}` |
|  | pick card 390 `{"card":390,"kind":"click"}` |
|  | pick card 200 `{"card":200,"kind":"click"}` |

### Game 427 (recordings/427.json.gz)

Decision 71 (sim step 71), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-056":1}` |

### Game 429 (recordings/429.json.gz)

Decision 93 (sim step 93), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[140]` | `[]` |

### Game 432 (recordings/432.json.gz)

Decision 45 (sim step 45), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-052":1}` | `{"OP17-045":1,"OP17-052":1}` |

### Game 433 (recordings/433.json.gz)

Decision 350 (sim step 350), Table: table: shown.sick (OP09-051) [PlayerTurn_Action]

shown[0].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":true,"silenced":false,"uid":430}` | `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":false,"silenced":false,"uid":430}` |

### Game 434 (recordings/434.json.gz)

Decision 112 (sim step 112), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-40]` | `[]` |

### Game 435 (recordings/435.json.gz)

Decision 146 (sim step 146), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -340 `{"card":-340,"kind":"click"}` |
|  | pick card -390 `{"card":-390,"kind":"click"}` |
|  | pick card -410 `{"card":-410,"kind":"click"}` |
|  | pick card -370 `{"card":-370,"kind":"click"}` |
|  | pick card -300 `{"card":-300,"kind":"click"}` |

### Game 436 (recordings/436.json.gz)

Decision 60 (sim step 60), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |
|  | pick card 80 `{"card":80,"kind":"click"}` |
|  | pick card 330 `{"card":330,"kind":"click"}` |
|  | pick card 480 `{"card":480,"kind":"click"}` |

### Game 437 (recordings/437.json.gz)

Decision 80 (sim step 80), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-055":1}` |

### Game 440 (recordings/440.json.gz)

Decision 180 (sim step 180), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-054":1}` | `{"OP17-040":1,"OP17-054":1}` |

### Game 441 (recordings/441.json.gz)

Decision 275 (sim step 275), Table: table: shown.sick (OP09-051) [PlayerTurn_Action]

shown[0].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":true,"silenced":false,"uid":410}` | `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":false,"silenced":false,"uid":410}` |

### Game 442 (recordings/442.json.gz)

Decision 249 (sim step 249), Gap: gap: the engine is at PlayerTurn_Action but the recording is at PlayerTurn_Action

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"actor":0,"phase":"PlayerTurn_Action"}` | `{"actor":1,"phase":"PlayerTurn_Action"}` |

### Game 446 (recordings/446.json.gz)

Decision 133 (sim step 133), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 220 `{"card":220,"kind":"click"}` |
|  | pick card 20 `{"card":20,"kind":"click"}` |
|  | pick card 170 `{"card":170,"kind":"click"}` |
|  | pick card 450 `{"card":450,"kind":"click"}` |
|  | pick card 30 `{"card":30,"kind":"click"}` |

### Game 450 (recordings/450.json.gz)

Decision 63 (sim step 63), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 190 `{"card":190,"kind":"click"}` |
|  | pick card 210 `{"card":210,"kind":"click"}` |
|  | pick card 130 `{"card":130,"kind":"click"}` |
|  | pick card 260 `{"card":260,"kind":"click"}` |
|  | pick card 480 `{"card":480,"kind":"click"}` |

### Game 452 (recordings/452.json.gz)

Decision 265 (sim step 265), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-90]` | `[]` |

### Game 456 (recordings/456.json.gz)

Decision 217 (sim step 217), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-140]` | `[]` |

### Game 465 (recordings/465.json.gz)

Decision 90 (sim step 90), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-300]` | `[]` |

### Game 466 (recordings/466.json.gz)

Decision 164 (sim step 164), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 160 `{"card":160,"kind":"click"}` |
|  | pick card 90 `{"card":90,"kind":"click"}` |
|  | pick card 500 `{"card":500,"kind":"click"}` |
|  | pick card 290 `{"card":290,"kind":"click"}` |
|  | pick card 300 `{"card":300,"kind":"click"}` |
|  | pick card 400 `{"card":400,"kind":"click"}` |
|  | pick card 490 `{"card":490,"kind":"click"}` |

### Game 468 (recordings/468.json.gz)

Decision 92 (sim step 92), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[70,60]` | `[]` |

### Game 469 (recordings/469.json.gz)

Decision 113 (sim step 113), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-054":1}` | `{"OP17-054":1,"OP17-056":1}` |

### Game 470 (recordings/470.json.gz)

Decision 133 (sim step 133), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 190 `{"card":190,"kind":"click"}` |
|  | pick card 220 `{"card":220,"kind":"click"}` |
|  | pick card 340 `{"card":340,"kind":"click"}` |
|  | pick card 500 `{"card":500,"kind":"click"}` |

### Game 471 (recordings/471.json.gz)

Decision 229 (sim step 229), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"EB05-028":1}` |

### Game 472 (recordings/472.json.gz)

Decision 90 (sim step 90), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 390 `{"card":390,"kind":"click"}` |
|  | pick card 420 `{"card":420,"kind":"click"}` |
|  | pick card 410 `{"card":410,"kind":"click"}` |
|  | pick card 70 `{"card":70,"kind":"click"}` |
|  | pick card 10 `{"card":10,"kind":"click"}` |
|  | pick card 100 `{"card":100,"kind":"click"}` |
|  | pick card 170 `{"card":170,"kind":"click"}` |
|  | pick card 450 `{"card":450,"kind":"click"}` |

### Game 474 (recordings/474.json.gz)

Decision 109 (sim step 109), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[270]` | `[]` |

### Game 477 (recordings/477.json.gz)

Decision 35 (sim step 35), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[120]` | `[]` |

### Game 478 (recordings/478.json.gz)

Decision 105 (sim step 105), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[110]` | `[]` |

### Game 482 (recordings/482.json.gz)

Decision 128 (sim step 128), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP08-051":1}` |

### Game 484 (recordings/484.json.gz)

Decision 266 (sim step 266), Table: table: shown.sick (OP09-051) [PlayerTurn_Action]

shown[3].sick differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":true,"silenced":false,"uid":-420}` | `{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":false,"silenced":false,"uid":-420}` |

### Game 487 (recordings/487.json.gz)

Decision 188 (sim step 188), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -280 `{"card":-280,"kind":"click"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |
|  | pick card -180 `{"card":-180,"kind":"click"}` |

### Game 491 (recordings/491.json.gz)

Decision 123 (sim step 123), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-100]` | `[]` |

### Game 493 (recordings/493.json.gz)

Decision 78 (sim step 78), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -250 `{"card":-250,"kind":"click"}` |
|  | pick card -420 `{"card":-420,"kind":"click"}` |
|  | pick card -190 `{"card":-190,"kind":"click"}` |
|  | pick card -130 `{"card":-130,"kind":"click"}` |
|  | pick card -410 `{"card":-410,"kind":"click"}` |

### Game 494 (recordings/494.json.gz)

Decision 107 (sim step 107), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[90,50]` | `[]` |

### Game 496 (recordings/496.json.gz)

Decision 140 (sim step 140), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-045":1}` |

### Game 498 (recordings/498.json.gz)

Decision 363 (sim step 363), Gap: gap: the engine is at GameOver but the recording is at PlayerTurn_Action

the recording offers deploy OP17-049 (hand) and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"actor":0,"phase":"PlayerTurn_Action"}` | `{"actor":0,"phase":"GameOver"}` |

### Game 499 (recordings/499.json.gz)

Decision 64 (sim step 64), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -80 `{"card":-80,"kind":"click"}` |
|  | pick card -390 `{"card":-390,"kind":"click"}` |
|  | pick card -90 `{"card":-90,"kind":"click"}` |
|  | pick card -130 `{"card":-130,"kind":"click"}` |
|  | pick card -240 `{"card":-240,"kind":"click"}` |
|  | pick card -100 `{"card":-100,"kind":"click"}` |

### Game 502 (recordings/502.json.gz)

Decision 84 (sim step 84), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[90]` | `[]` |

### Game 503 (recordings/503.json.gz)

Decision 118 (sim step 118), Gap: gap: the engine is at PlayerTurn_Action but the recording is at PlayerTurn_Action

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"actor":1,"phase":"PlayerTurn_Action"}` | `{"actor":0,"phase":"PlayerTurn_Action"}` |

### Game 506 (recordings/506.json.gz)

Decision 198 (sim step 198), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[280]` | `[]` |

### Game 509 (recordings/509.json.gz)

Decision 15 (sim step 15), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-049":1}` |

### Game 510 (recordings/510.json.gz)

Decision 55 (sim step 55), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[330,70]` | `[]` |

### Game 512 (recordings/512.json.gz)

Decision 73 (sim step 73), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[70]` | `[]` |

### Game 514 (recordings/514.json.gz)

Decision 103 (sim step 103), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 300 `{"card":300,"kind":"click"}` |
|  | pick card 330 `{"card":330,"kind":"click"}` |
|  | pick card 230 `{"card":230,"kind":"click"}` |
|  | pick card 340 `{"card":340,"kind":"click"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |
|  | pick card 440 `{"card":440,"kind":"click"}` |

### Game 515 (recordings/515.json.gz)

Decision 144 (sim step 144), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-70]` | `[]` |

### Game 517 (recordings/517.json.gz)

Decision 84 (sim step 84), Table: table: players.trash [Life_ActivateTrigger]

players[0].trash differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[{"cost":1,"don":0,"face_up":true,"id":"OP09-057","power":0,"rested":false,"sick":false,"silenced":false,"uid":480},{"cost":1,"don":0,"face_up":true,"id":"OP09-057","power":0,"rested":false,"sick":false,"silenced":false,"uid":450},{"cost":6,"don":0,"face_up":true,"id":"OP16-051","power":7000,"rested":false,"sick":false,"silenced":false,"uid":260},{"cost":8,"don":0,"face_up":true,"id":"ST25-003","p...` | `[{"cost":1,"don":0,"face_up":true,"id":"OP09-057","power":0,"rested":false,"sick":false,"silenced":false,"uid":480},{"cost":1,"don":0,"face_up":true,"id":"OP09-057","power":0,"rested":false,"sick":false,"silenced":false,"uid":450},{"cost":6,"don":0,"face_up":true,"id":"OP16-051","power":7000,"rested":false,"sick":false,"silenced":false,"uid":260},{"cost":8,"don":0,"face_up":true,"id":"ST25-003","p...` |

### Game 519 (recordings/519.json.gz)

Decision 67 (sim step 67), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -90 `{"card":-90,"kind":"click"}` |
|  | pick card -180 `{"card":-180,"kind":"click"}` |
|  | pick card -120 `{"card":-120,"kind":"click"}` |
|  | pick card -310 `{"card":-310,"kind":"click"}` |
|  | pick card -410 `{"card":-410,"kind":"click"}` |
|  | pick card -110 `{"card":-110,"kind":"click"}` |
|  | pick card -400 `{"card":-400,"kind":"click"}` |
|  | pick card -170 `{"card":-170,"kind":"click"}` |
|  | pick card -390 `{"card":-390,"kind":"click"}` |

### Game 524 (recordings/524.json.gz)

Decision 113 (sim step 113), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[240]` | `[]` |

### Game 526 (recordings/526.json.gz)

Decision 112 (sim step 112), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 340 `{"card":340,"kind":"click"}` |
|  | pick card 330 `{"card":330,"kind":"click"}` |
|  | pick card 220 `{"card":220,"kind":"click"}` |

### Game 529 (recordings/529.json.gz)

Decision 59 (sim step 59), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-80,-230]` | `[]` |

### Game 530 (recordings/530.json.gz)

Decision 154 (sim step 154), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[300,70]` | `[]` |

### Game 543 (recordings/543.json.gz)

Decision 127 (sim step 127), Table: table: players.trash [Life_ActivateTrigger]

players[0].trash differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[{"cost":1,"don":0,"face_up":true,"id":"OP09-057","power":0,"rested":false,"sick":false,"silenced":false,"uid":460},{"cost":6,"don":0,"face_up":true,"id":"ST33-004","power":6000,"rested":false,"sick":false,"silenced":false,"uid":290},{"cost":8,"don":0,"face_up":true,"id":"ST25-003","power":7000,"rested":false,"sick":false,"silenced":false,"uid":330},{"cost":4,"don":0,"face_up":true,"id":"ST25-001"...` | `[{"cost":1,"don":0,"face_up":true,"id":"OP09-057","power":0,"rested":false,"sick":false,"silenced":false,"uid":460},{"cost":6,"don":0,"face_up":true,"id":"ST33-004","power":6000,"rested":false,"sick":false,"silenced":false,"uid":290},{"cost":8,"don":0,"face_up":true,"id":"ST25-003","power":7000,"rested":false,"sick":false,"silenced":false,"uid":330},{"cost":4,"don":0,"face_up":true,"id":"ST25-001"...` |

### Game 547 (recordings/547.json.gz)

Decision 33 (sim step 33), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-052":1}` | `{"OP17-052":1,"OP17-118":1}` |

### Game 557 (recordings/557.json.gz)

Decision 169 (sim step 169), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |
|  | pick card -480 `{"card":-480,"kind":"click"}` |

### Game 560 (recordings/560.json.gz)

Decision 61 (sim step 61), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[70]` | `[]` |

### Game 562 (recordings/562.json.gz)

Decision 94 (sim step 94), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-048":1}` |

### Game 564 (recordings/564.json.gz)

Decision 250 (sim step 250), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[80,90]` | `[]` |

### Game 566 (recordings/566.json.gz)

Decision 83 (sim step 83), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[300]` | `[]` |

### Game 567 (recordings/567.json.gz)

Decision 31 (sim step 31), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-054":1}` | `{"OP17-046":1,"OP17-054":1}` |

### Game 569 (recordings/569.json.gz)

Decision 150 (sim step 150), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP09-057":1}` |

### Game 578 (recordings/578.json.gz)

Decision 51 (sim step 51), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-045":1}` | `{"OP17-045":1,"OP17-052":1}` |

### Game 585 (recordings/585.json.gz)

Decision 47 (sim step 47), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-90,-330]` | `[]` |

### Game 587 (recordings/587.json.gz)

Decision 119 (sim step 119), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-270]` | `[]` |

### Game 589 (recordings/589.json.gz)

Decision 95 (sim step 95), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -60 `{"card":-60,"kind":"click"}` |
|  | pick card -170 `{"card":-170,"kind":"click"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |
|  | pick card -440 `{"card":-440,"kind":"click"}` |
|  | pick card -50 `{"card":-50,"kind":"click"}` |
|  | pick card -150 `{"card":-150,"kind":"click"}` |

### Game 590 (recordings/590.json.gz)

Decision 53 (sim step 53), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[80]` | `[]` |

### Game 592 (recordings/592.json.gz)

Decision 100 (sim step 100), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[310,60]` | `[]` |

### Game 594 (recordings/594.json.gz)

Decision 43 (sim step 43), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-054":1}` |

### Game 601 (recordings/601.json.gz)

Decision 182 (sim step 182), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -270 `{"card":-270,"kind":"click"}` |
|  | pick card -60 `{"card":-60,"kind":"click"}` |
|  | pick card -340 `{"card":-340,"kind":"click"}` |
|  | pick card -170 `{"card":-170,"kind":"click"}` |
|  | pick card -40 `{"card":-40,"kind":"click"}` |
|  | pick card -10 `{"card":-10,"kind":"click"}` |

### Game 602 (recordings/602.json.gz)

Decision 43 (sim step 43), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[70]` | `[]` |

### Game 613 (recordings/613.json.gz)

Decision 189 (sim step 189), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-160]` | `[]` |

### Game 614 (recordings/614.json.gz)

Decision 44 (sim step 44), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP08-051":1}` | `{"OP08-051":1,"OP17-044":1}` |

### Game 615 (recordings/615.json.gz)

Decision 234 (sim step 234), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-90]` | `[]` |

### Game 616 (recordings/616.json.gz)

Decision 73 (sim step 73), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 40 `{"card":40,"kind":"click"}` |
|  | pick card 470 `{"card":470,"kind":"click"}` |
|  | pick card 90 `{"card":90,"kind":"click"}` |
|  | pick card 500 `{"card":500,"kind":"click"}` |
|  | pick card 30 `{"card":30,"kind":"click"}` |
|  | pick card 340 `{"card":340,"kind":"click"}` |
|  | pick card 490 `{"card":490,"kind":"click"}` |

### Game 617 (recordings/617.json.gz)

Decision 115 (sim step 115), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -70 `{"card":-70,"kind":"click"}` |
|  | pick card -240 `{"card":-240,"kind":"click"}` |
|  | pick card -10 `{"card":-10,"kind":"click"}` |

### Game 621 (recordings/621.json.gz)

Decision 67 (sim step 67), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |
|  | pick card -30 `{"card":-30,"kind":"click"}` |

### Game 622 (recordings/622.json.gz)

Decision 108 (sim step 108), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 340 `{"card":340,"kind":"click"}` |
|  | pick card 200 `{"card":200,"kind":"click"}` |

### Game 625 (recordings/625.json.gz)

Decision 81 (sim step 81), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-340,-70]` | `[]` |

### Game 628 (recordings/628.json.gz)

Decision 26 (sim step 26), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[90]` | `[]` |

### Game 632 (recordings/632.json.gz)

Decision 31 (sim step 31), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-055":1}` |

### Game 634 (recordings/634.json.gz)

Decision 106 (sim step 106), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 370 `{"card":370,"kind":"click"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |
|  | pick card 80 `{"card":80,"kind":"click"}` |
|  | pick card 30 `{"card":30,"kind":"click"}` |
|  | pick card 100 `{"card":100,"kind":"click"}` |
|  | pick card 70 `{"card":70,"kind":"click"}` |

### Game 635 (recordings/635.json.gz)

Decision 70 (sim step 70), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -240 `{"card":-240,"kind":"click"}` |
|  | pick card -230 `{"card":-230,"kind":"click"}` |
|  | pick card -340 `{"card":-340,"kind":"click"}` |
|  | pick card -320 `{"card":-320,"kind":"click"}` |
|  | pick card -490 `{"card":-490,"kind":"click"}` |
|  | pick card -420 `{"card":-420,"kind":"click"}` |
|  | pick card -110 `{"card":-110,"kind":"click"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |
|  | pick card -20 `{"card":-20,"kind":"click"}` |
|  | pick card -330 `{"card":-330,"kind":"click"}` |
|  | pick card -140 `{"card":-140,"kind":"click"}` |

### Game 637 (recordings/637.json.gz)

Decision 198 (sim step 198), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -270 `{"card":-270,"kind":"click"}` |
|  | pick card -310 `{"card":-310,"kind":"click"}` |
|  | pick card -200 `{"card":-200,"kind":"click"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |

### Game 643 (recordings/643.json.gz)

Decision 101 (sim step 101), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-270]` | `[]` |

### Game 646 (recordings/646.json.gz)

Decision 95 (sim step 95), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 280 `{"card":280,"kind":"click"}` |
|  | pick card 340 `{"card":340,"kind":"click"}` |
|  | pick card 210 `{"card":210,"kind":"click"}` |
|  | pick card 330 `{"card":330,"kind":"click"}` |
|  | pick card 480 `{"card":480,"kind":"click"}` |
|  | pick card 100 `{"card":100,"kind":"click"}` |

### Game 648 (recordings/648.json.gz)

Decision 89 (sim step 89), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 420 `{"card":420,"kind":"click"}` |
|  | pick card 340 `{"card":340,"kind":"click"}` |
|  | pick card 210 `{"card":210,"kind":"click"}` |
|  | pick card 60 `{"card":60,"kind":"click"}` |
|  | pick card 380 `{"card":380,"kind":"click"}` |

### Game 649 (recordings/649.json.gz)

Decision 63 (sim step 63), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -10 `{"card":-10,"kind":"click"}` |
|  | pick card -300 `{"card":-300,"kind":"click"}` |
|  | pick card -280 `{"card":-280,"kind":"click"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |
|  | pick card -310 `{"card":-310,"kind":"click"}` |
|  | pick card -420 `{"card":-420,"kind":"click"}` |
|  | pick card -180 `{"card":-180,"kind":"click"}` |

### Game 651 (recordings/651.json.gz)

Decision 190 (sim step 190), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -340 `{"card":-340,"kind":"click"}` |
|  | pick card -300 `{"card":-300,"kind":"click"}` |
|  | pick card -280 `{"card":-280,"kind":"click"}` |
|  | pick card -140 `{"card":-140,"kind":"click"}` |
|  | pick card -70 `{"card":-70,"kind":"click"}` |
|  | pick card -40 `{"card":-40,"kind":"click"}` |

### Game 655 (recordings/655.json.gz)

Decision 52 (sim step 52), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -320 `{"card":-320,"kind":"click"}` |
|  | pick card -310 `{"card":-310,"kind":"click"}` |
|  | pick card -200 `{"card":-200,"kind":"click"}` |
|  | pick card -210 `{"card":-210,"kind":"click"}` |
|  | pick card -30 `{"card":-30,"kind":"click"}` |

### Game 656 (recordings/656.json.gz)

Decision 128 (sim step 128), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP08-051":1}` |

### Game 657 (recordings/657.json.gz)

Decision 129 (sim step 129), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-60,-340]` | `[]` |

### Game 663 (recordings/663.json.gz)

Decision 122 (sim step 122), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -250 `{"card":-250,"kind":"click"}` |
|  | pick card -230 `{"card":-230,"kind":"click"}` |
|  | pick card -90 `{"card":-90,"kind":"click"}` |
|  | pick card -310 `{"card":-310,"kind":"click"}` |
|  | pick card -20 `{"card":-20,"kind":"click"}` |

### Game 665 (recordings/665.json.gz)

Decision 36 (sim step 36), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-045":1}` |

### Game 666 (recordings/666.json.gz)

Decision 53 (sim step 53), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 320 `{"card":320,"kind":"click"}` |
|  | pick card 120 `{"card":120,"kind":"click"}` |
|  | pick card 410 `{"card":410,"kind":"click"}` |
|  | pick card 30 `{"card":30,"kind":"click"}` |
|  | pick card 260 `{"card":260,"kind":"click"}` |
|  | pick card 190 `{"card":190,"kind":"click"}` |
|  | pick card 370 `{"card":370,"kind":"click"}` |

### Game 670 (recordings/670.json.gz)

Decision 112 (sim step 112), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 270 `{"card":270,"kind":"click"}` |
|  | pick card 300 `{"card":300,"kind":"click"}` |
|  | pick card 370 `{"card":370,"kind":"click"}` |
|  | pick card 60 `{"card":60,"kind":"click"}` |
|  | pick card 450 `{"card":450,"kind":"click"}` |
|  | pick card 400 `{"card":400,"kind":"click"}` |
|  | pick card 410 `{"card":410,"kind":"click"}` |

### Game 674 (recordings/674.json.gz)

Decision 34 (sim step 34), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 350 `{"card":350,"kind":"click"}` |
|  | pick card 290 `{"card":290,"kind":"click"}` |
|  | pick card 400 `{"card":400,"kind":"click"}` |
|  | pick card 280 `{"card":280,"kind":"click"}` |
|  | pick card 330 `{"card":330,"kind":"click"}` |

### Game 675 (recordings/675.json.gz)

Decision 115 (sim step 115), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-80]` | `[]` |

### Game 676 (recordings/676.json.gz)

Decision 35 (sim step 35), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-040":1}` | `{"OP17-040":1,"OP17-048":1}` |

### Game 678 (recordings/678.json.gz)

Decision 23 (sim step 23), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-040":1}` |

### Game 681 (recordings/681.json.gz)

Decision 51 (sim step 51), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -390 `{"card":-390,"kind":"click"}` |
|  | pick card -380 `{"card":-380,"kind":"click"}` |
|  | pick card -320 `{"card":-320,"kind":"click"}` |
|  | pick card -300 `{"card":-300,"kind":"click"}` |
|  | pick card -420 `{"card":-420,"kind":"click"}` |
|  | pick card -440 `{"card":-440,"kind":"click"}` |
|  | pick card -450 `{"card":-450,"kind":"click"}` |
|  | pick card -100 `{"card":-100,"kind":"click"}` |

### Game 683 (recordings/683.json.gz)

Decision 21 (sim step 21), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-048":1}` | `{"EB05-028":1,"OP17-048":1}` |

### Game 685 (recordings/685.json.gz)

Decision 29 (sim step 29), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-220]` | `[]` |

### Game 686 (recordings/686.json.gz)

Decision 193 (sim step 193), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[70]` | `[]` |

### Game 687 (recordings/687.json.gz)

Decision 58 (sim step 58), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |
|  | pick card -380 `{"card":-380,"kind":"click"}` |
|  | pick card -230 `{"card":-230,"kind":"click"}` |
|  | pick card -270 `{"card":-270,"kind":"click"}` |
|  | pick card -110 `{"card":-110,"kind":"click"}` |
|  | pick card -10 `{"card":-10,"kind":"click"}` |
|  | pick card -410 `{"card":-410,"kind":"click"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -400 `{"card":-400,"kind":"click"}` |
|  | pick card -150 `{"card":-150,"kind":"click"}` |

### Game 690 (recordings/690.json.gz)

Decision 34 (sim step 34), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 100 `{"card":100,"kind":"click"}` |
|  | pick card 10 `{"card":10,"kind":"click"}` |
|  | pick card 200 `{"card":200,"kind":"click"}` |
|  | pick card 500 `{"card":500,"kind":"click"}` |
|  | pick card 250 `{"card":250,"kind":"click"}` |
|  | pick card 460 `{"card":460,"kind":"click"}` |
|  | pick card 190 `{"card":190,"kind":"click"}` |

### Game 691 (recordings/691.json.gz)

Decision 126 (sim step 126), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -60 `{"card":-60,"kind":"click"}` |
|  | pick card -230 `{"card":-230,"kind":"click"}` |
|  | pick card -120 `{"card":-120,"kind":"click"}` |

### Game 692 (recordings/692.json.gz)

Decision 73 (sim step 73), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[90]` | `[]` |

### Game 695 (recordings/695.json.gz)

Decision 123 (sim step 123), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-90,-80]` | `[]` |

### Game 697 (recordings/697.json.gz)

Decision 41 (sim step 41), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-040":1}` | `{"OP17-040":1,"OP17-046":1}` |

### Game 699 (recordings/699.json.gz)

Decision 145 (sim step 145), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -80 `{"card":-80,"kind":"click"}` |
|  | pick card -380 `{"card":-380,"kind":"click"}` |
|  | pick card -10 `{"card":-10,"kind":"click"}` |
|  | pick card -460 `{"card":-460,"kind":"click"}` |
|  | pick card -260 `{"card":-260,"kind":"click"}` |

### Game 703 (recordings/703.json.gz)

Decision 159 (sim step 159), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-350]` | `[]` |

### Game 704 (recordings/704.json.gz)

Decision 110 (sim step 110), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[80]` | `[]` |

### Game 705 (recordings/705.json.gz)

Decision 101 (sim step 101), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-80,-330]` | `[]` |

### Game 706 (recordings/706.json.gz)

Decision 183 (sim step 183), Table: table: players.trash [Life_ActivateTrigger]

players[1].trash differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[{"cost":7,"don":0,"face_up":true,"id":"P-084","power":8000,"rested":false,"sick":false,"silenced":false,"uid":-320},{"cost":7,"don":0,"face_up":true,"id":"P-084","power":8000,"rested":false,"sick":false,"silenced":false,"uid":-300},{"cost":4,"don":0,"face_up":true,"id":"ST25-001","power":5000,"rested":false,"sick":false,"silenced":false,"uid":-110},{"cost":4,"don":0,"face_up":true,"id":"ST25-001"...` | `[{"cost":7,"don":0,"face_up":true,"id":"P-084","power":8000,"rested":false,"sick":false,"silenced":false,"uid":-320},{"cost":7,"don":0,"face_up":true,"id":"P-084","power":8000,"rested":false,"sick":false,"silenced":false,"uid":-300},{"cost":4,"don":0,"face_up":true,"id":"ST25-001","power":5000,"rested":false,"sick":false,"silenced":false,"uid":-110},{"cost":4,"don":0,"face_up":true,"id":"ST25-001"...` |

### Game 708 (recordings/708.json.gz)

Decision 116 (sim step 116), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 90 `{"card":90,"kind":"click"}` |
|  | pick card 490 `{"card":490,"kind":"click"}` |
|  | pick card 480 `{"card":480,"kind":"click"}` |
|  | pick card 60 `{"card":60,"kind":"click"}` |

### Game 714 (recordings/714.json.gz)

Decision 50 (sim step 50), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-049":1}` |

### Game 720 (recordings/720.json.gz)

Decision 98 (sim step 98), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[70]` | `[]` |

### Game 723 (recordings/723.json.gz)

Decision 129 (sim step 129), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-80,-40]` | `[]` |

### Game 726 (recordings/726.json.gz)

Decision 133 (sim step 133), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[230]` | `[]` |

### Game 727 (recordings/727.json.gz)

Decision 44 (sim step 44), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -380 `{"card":-380,"kind":"click"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -40 `{"card":-40,"kind":"click"}` |
|  | pick card -30 `{"card":-30,"kind":"click"}` |
|  | pick card -130 `{"card":-130,"kind":"click"}` |
|  | pick card -10 `{"card":-10,"kind":"click"}` |
|  | pick card -390 `{"card":-390,"kind":"click"}` |
|  | pick card -310 `{"card":-310,"kind":"click"}` |
|  | pick card -450 `{"card":-450,"kind":"click"}` |
|  | pick card -110 `{"card":-110,"kind":"click"}` |
|  | pick card -280 `{"card":-280,"kind":"click"}` |

### Game 731 (recordings/731.json.gz)

Decision 144 (sim step 144), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-280]` | `[]` |

### Game 735 (recordings/735.json.gz)

Decision 156 (sim step 156), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-90,-290]` | `[]` |

### Game 740 (recordings/740.json.gz)

Decision 94 (sim step 94), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[60,220]` | `[]` |

### Game 741 (recordings/741.json.gz)

Decision 201 (sim step 201), Gap: gap: the engine is at PlayerTurn_Action but the recording is at PlayerTurn_Action

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"actor":1,"phase":"PlayerTurn_Action"}` | `{"actor":0,"phase":"PlayerTurn_Action"}` |

### Game 742 (recordings/742.json.gz)

Decision 126 (sim step 126), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[290]` | `[]` |

### Game 744 (recordings/744.json.gz)

Decision 171 (sim step 171), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 290 `{"card":290,"kind":"click"}` |
|  | pick card 20 `{"card":20,"kind":"click"}` |
|  | pick card 80 `{"card":80,"kind":"click"}` |
|  | pick card 60 `{"card":60,"kind":"click"}` |
|  | pick card 270 `{"card":270,"kind":"click"}` |

### Game 745 (recordings/745.json.gz)

Decision 128 (sim step 128), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -420 `{"card":-420,"kind":"click"}` |
|  | pick card -90 `{"card":-90,"kind":"click"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -180 `{"card":-180,"kind":"click"}` |
|  | pick card -480 `{"card":-480,"kind":"click"}` |
|  | pick card -490 `{"card":-490,"kind":"click"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |
|  | pick card -450 `{"card":-450,"kind":"click"}` |
|  | pick card -30 `{"card":-30,"kind":"click"}` |
|  | pick card -220 `{"card":-220,"kind":"click"}` |

### Game 747 (recordings/747.json.gz)

Decision 130 (sim step 130), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |
|  | pick card -320 `{"card":-320,"kind":"click"}` |
|  | pick card -170 `{"card":-170,"kind":"click"}` |
|  | pick card -430 `{"card":-430,"kind":"click"}` |

### Game 749 (recordings/749.json.gz)

Decision 110 (sim step 110), Table: table: players.trash [Life_ActivateTrigger]

players[0].trash differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[{"cost":7,"don":0,"face_up":true,"id":"P-084","power":8000,"rested":false,"sick":false,"silenced":false,"uid":300},{"cost":1,"don":0,"face_up":true,"id":"OP09-056","power":2000,"rested":false,"sick":false,"silenced":false,"uid":20},{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":false,"silenced":false,"uid":440},{"cost":4,"don":0,"face_up":true,"id":"OP16-056...` | `[{"cost":7,"don":0,"face_up":true,"id":"P-084","power":8000,"rested":false,"sick":false,"silenced":false,"uid":300},{"cost":1,"don":0,"face_up":true,"id":"OP09-056","power":2000,"rested":false,"sick":false,"silenced":false,"uid":20},{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":false,"silenced":false,"uid":440},{"cost":4,"don":0,"face_up":true,"id":"OP16-056...` |

### Game 752 (recordings/752.json.gz)

Decision 60 (sim step 60), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-048":1}` |

### Game 754 (recordings/754.json.gz)

Decision 152 (sim step 152), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[330,80]` | `[]` |

### Game 755 (recordings/755.json.gz)

Decision 119 (sim step 119), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-110]` | `[]` |

### Game 757 (recordings/757.json.gz)

Decision 93 (sim step 93), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -10 `{"card":-10,"kind":"click"}` |
|  | pick card -300 `{"card":-300,"kind":"click"}` |
|  | pick card -330 `{"card":-330,"kind":"click"}` |
|  | pick card -270 `{"card":-270,"kind":"click"}` |
|  | pick card -80 `{"card":-80,"kind":"click"}` |

### Game 758 (recordings/758.json.gz)

Decision 138 (sim step 138), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[80]` | `[]` |

### Game 764 (recordings/764.json.gz)

Decision 29 (sim step 29), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-048":1}` |

### Game 766 (recordings/766.json.gz)

Decision 59 (sim step 59), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[290,60]` | `[]` |

### Game 767 (recordings/767.json.gz)

Decision 25 (sim step 25), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP08-051":1}` | `{"OP08-051":1,"OP17-048":1}` |

### Game 768 (recordings/768.json.gz)

Decision 162 (sim step 162), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 470 `{"card":470,"kind":"click"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |

### Game 770 (recordings/770.json.gz)

Decision 52 (sim step 52), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[70,300]` | `[]` |

### Game 774 (recordings/774.json.gz)

Decision 146 (sim step 146), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[150,80]` | `[]` |

### Game 778 (recordings/778.json.gz)

Decision 102 (sim step 102), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[140,290]` | `[]` |

### Game 781 (recordings/781.json.gz)

Decision 191 (sim step 191), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-040":1}` |

### Game 783 (recordings/783.json.gz)

Decision 56 (sim step 56), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-048":1}` |

### Game 786 (recordings/786.json.gz)

Decision 37 (sim step 37), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-054":1}` |

### Game 792 (recordings/792.json.gz)

Decision 113 (sim step 113), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 290 `{"card":290,"kind":"click"}` |
|  | pick card 280 `{"card":280,"kind":"click"}` |
|  | pick card 70 `{"card":70,"kind":"click"}` |
|  | pick card 140 `{"card":140,"kind":"click"}` |
|  | pick card 40 `{"card":40,"kind":"click"}` |
|  | pick card 260 `{"card":260,"kind":"click"}` |

### Game 793 (recordings/793.json.gz)

Decision 24 (sim step 24), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -120 `{"card":-120,"kind":"click"}` |
|  | pick card -330 `{"card":-330,"kind":"click"}` |
|  | pick card -10 `{"card":-10,"kind":"click"}` |
|  | pick card -340 `{"card":-340,"kind":"click"}` |
|  | pick card -430 `{"card":-430,"kind":"click"}` |
|  | pick card -390 `{"card":-390,"kind":"click"}` |

### Game 798 (recordings/798.json.gz)

Decision 98 (sim step 98), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[60,320]` | `[]` |

### Game 802 (recordings/802.json.gz)

Decision 71 (sim step 71), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |
|  | pick card 20 `{"card":20,"kind":"click"}` |
|  | pick card 400 `{"card":400,"kind":"click"}` |
|  | pick card 460 `{"card":460,"kind":"click"}` |
|  | pick card 220 `{"card":220,"kind":"click"}` |

### Game 803 (recordings/803.json.gz)

Decision 152 (sim step 152), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-70]` | `[]` |

### Game 804 (recordings/804.json.gz)

Decision 164 (sim step 164), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[70,130]` | `[]` |

### Game 811 (recordings/811.json.gz)

Decision 59 (sim step 59), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-80,-270]` | `[]` |

### Game 814 (recordings/814.json.gz)

Decision 99 (sim step 99), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[100]` | `[]` |

### Game 819 (recordings/819.json.gz)

Decision 35 (sim step 35), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-60]` | `[]` |

### Game 824 (recordings/824.json.gz)

Decision 87 (sim step 87), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP08-051":1}` | `{"OP08-051":1,"OP17-054":1}` |

### Game 826 (recordings/826.json.gz)

Decision 32 (sim step 32), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 410 `{"card":410,"kind":"click"}` |
|  | pick card 80 `{"card":80,"kind":"click"}` |
|  | pick card 250 `{"card":250,"kind":"click"}` |
|  | pick card 480 `{"card":480,"kind":"click"}` |
|  | pick card 200 `{"card":200,"kind":"click"}` |
|  | pick card 490 `{"card":490,"kind":"click"}` |

### Game 831 (recordings/831.json.gz)

Decision 88 (sim step 88), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-340,-60]` | `[]` |

### Game 836 (recordings/836.json.gz)

Decision 72 (sim step 72), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 300 `{"card":300,"kind":"click"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |
|  | pick card 80 `{"card":80,"kind":"click"}` |
|  | pick card 230 `{"card":230,"kind":"click"}` |
|  | pick card 110 `{"card":110,"kind":"click"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |

### Game 837 (recordings/837.json.gz)

Decision 113 (sim step 113), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-045":1}` |

### Game 839 (recordings/839.json.gz)

Decision 76 (sim step 76), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -400 `{"card":-400,"kind":"click"}` |
|  | pick card -380 `{"card":-380,"kind":"click"}` |
|  | pick card -150 `{"card":-150,"kind":"click"}` |
|  | pick card -240 `{"card":-240,"kind":"click"}` |
|  | pick card -420 `{"card":-420,"kind":"click"}` |
|  | pick card -200 `{"card":-200,"kind":"click"}` |

### Game 840 (recordings/840.json.gz)

Decision 55 (sim step 55), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 460 `{"card":460,"kind":"click"}` |
|  | pick card 380 `{"card":380,"kind":"click"}` |
|  | pick card 310 `{"card":310,"kind":"click"}` |
|  | pick card 320 `{"card":320,"kind":"click"}` |
|  | pick card 230 `{"card":230,"kind":"click"}` |
|  | pick card 420 `{"card":420,"kind":"click"}` |
|  | pick card 170 `{"card":170,"kind":"click"}` |
|  | pick card 430 `{"card":430,"kind":"click"}` |
|  | pick card 290 `{"card":290,"kind":"click"}` |

### Game 841 (recordings/841.json.gz)

Decision 176 (sim step 176), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -380 `{"card":-380,"kind":"click"}` |
|  | pick card -160 `{"card":-160,"kind":"click"}` |
|  | pick card -100 `{"card":-100,"kind":"click"}` |
|  | pick card -410 `{"card":-410,"kind":"click"}` |
|  | pick card -140 `{"card":-140,"kind":"click"}` |
|  | pick card -480 `{"card":-480,"kind":"click"}` |

### Game 842 (recordings/842.json.gz)

Decision 60 (sim step 60), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[220,80]` | `[]` |

### Game 844 (recordings/844.json.gz)

Decision 30 (sim step 30), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-048":1}` |

### Game 846 (recordings/846.json.gz)

Decision 49 (sim step 49), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[330,60]` | `[]` |

### Game 848 (recordings/848.json.gz)

Decision 120 (sim step 120), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 270 `{"card":270,"kind":"click"}` |
|  | pick card 90 `{"card":90,"kind":"click"}` |
|  | pick card 380 `{"card":380,"kind":"click"}` |
|  | pick card 70 `{"card":70,"kind":"click"}` |
|  | pick card 440 `{"card":440,"kind":"click"}` |

### Game 849 (recordings/849.json.gz)

Decision 101 (sim step 101), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-049":1}` | `{"OP17-044":1,"OP17-049":1}` |

### Game 855 (recordings/855.json.gz)

Decision 116 (sim step 116), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-045":1}` |

### Game 856 (recordings/856.json.gz)

Decision 123 (sim step 123), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 350 `{"card":350,"kind":"click"}` |
|  | pick card 410 `{"card":410,"kind":"click"}` |

### Game 857 (recordings/857.json.gz)

Decision 118 (sim step 118), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-60]` | `[]` |

### Game 861 (recordings/861.json.gz)

Decision 29 (sim step 29), Table: table: players.trash [Life_ActivateTrigger]

players[0].trash differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[{"cost":4,"don":0,"face_up":true,"id":"ST25-001","power":5000,"rested":false,"sick":false,"silenced":false,"uid":110},{"cost":7,"don":0,"face_up":true,"id":"OP06-058","power":0,"rested":false,"sick":false,"silenced":false,"uid":500}]` | `[{"cost":4,"don":0,"face_up":true,"id":"ST25-001","power":5000,"rested":false,"sick":false,"silenced":false,"uid":110}]` |

### Game 864 (recordings/864.json.gz)

Decision 117 (sim step 117), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[80]` | `[]` |

### Game 865 (recordings/865.json.gz)

Decision 92 (sim step 92), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |
|  | pick card -490 `{"card":-490,"kind":"click"}` |
|  | pick card -190 `{"card":-190,"kind":"click"}` |
|  | pick card -370 `{"card":-370,"kind":"click"}` |
|  | pick card -280 `{"card":-280,"kind":"click"}` |
|  | pick card -110 `{"card":-110,"kind":"click"}` |
|  | pick card -50 `{"card":-50,"kind":"click"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |
|  | pick card -330 `{"card":-330,"kind":"click"}` |

### Game 868 (recordings/868.json.gz)

Decision 28 (sim step 28), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"EB05-028":1}` |

### Game 872 (recordings/872.json.gz)

Decision 70 (sim step 70), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 340 `{"card":340,"kind":"click"}` |
|  | pick card 460 `{"card":460,"kind":"click"}` |
|  | pick card 200 `{"card":200,"kind":"click"}` |
|  | pick card 310 `{"card":310,"kind":"click"}` |
|  | pick card 440 `{"card":440,"kind":"click"}` |
|  | pick card 90 `{"card":90,"kind":"click"}` |
|  | pick card 320 `{"card":320,"kind":"click"}` |

### Game 873 (recordings/873.json.gz)

Decision 134 (sim step 134), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-80]` | `[]` |

### Game 876 (recordings/876.json.gz)

Decision 107 (sim step 107), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 350 `{"card":350,"kind":"click"}` |
|  | pick card 310 `{"card":310,"kind":"click"}` |
|  | pick card 420 `{"card":420,"kind":"click"}` |
|  | pick card 170 `{"card":170,"kind":"click"}` |
|  | pick card 110 `{"card":110,"kind":"click"}` |
|  | pick card 330 `{"card":330,"kind":"click"}` |

### Game 877 (recordings/877.json.gz)

Decision 234 (sim step 234), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-270]` | `[]` |

### Game 880 (recordings/880.json.gz)

Decision 77 (sim step 77), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[60,270]` | `[]` |

### Game 882 (recordings/882.json.gz)

Decision 51 (sim step 51), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[220,290]` | `[]` |

### Game 883 (recordings/883.json.gz)

Decision 112 (sim step 112), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-350]` | `[]` |

### Game 884 (recordings/884.json.gz)

Decision 35 (sim step 35), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-052":1}` |

### Game 886 (recordings/886.json.gz)

Decision 41 (sim step 41), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-040":1}` | `{"OP17-040":1,"OP17-045":1}` |

### Game 889 (recordings/889.json.gz)

Decision 25 (sim step 25), Table: table: players.trash [Life_ActivateTrigger]

players[0].trash differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[{"cost":7,"don":0,"face_up":true,"id":"OP06-058","power":0,"rested":false,"sick":false,"silenced":false,"uid":490}]` | `[]` |

### Game 894 (recordings/894.json.gz)

Decision 124 (sim step 124), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[300]` | `[]` |

### Game 895 (recordings/895.json.gz)

Decision 122 (sim step 122), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |
|  | pick card -70 `{"card":-70,"kind":"click"}` |
|  | pick card -440 `{"card":-440,"kind":"click"}` |
|  | pick card -190 `{"card":-190,"kind":"click"}` |
|  | pick card -330 `{"card":-330,"kind":"click"}` |

### Game 897 (recordings/897.json.gz)

Decision 100 (sim step 100), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -30 `{"card":-30,"kind":"click"}` |
|  | pick card -270 `{"card":-270,"kind":"click"}` |
|  | pick card -130 `{"card":-130,"kind":"click"}` |
|  | pick card -100 `{"card":-100,"kind":"click"}` |
|  | pick card -40 `{"card":-40,"kind":"click"}` |
|  | pick card -460 `{"card":-460,"kind":"click"}` |

### Game 900 (recordings/900.json.gz)

Decision 112 (sim step 112), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 390 `{"card":390,"kind":"click"}` |
|  | pick card 230 `{"card":230,"kind":"click"}` |
|  | pick card 320 `{"card":320,"kind":"click"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |

### Game 903 (recordings/903.json.gz)

Decision 169 (sim step 169), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-240]` | `[]` |

### Game 906 (recordings/906.json.gz)

Decision 110 (sim step 110), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 300 `{"card":300,"kind":"click"}` |
|  | pick card 350 `{"card":350,"kind":"click"}` |

### Game 910 (recordings/910.json.gz)

Decision 55 (sim step 55), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 100 `{"card":100,"kind":"click"}` |
|  | pick card 210 `{"card":210,"kind":"click"}` |
|  | pick card 180 `{"card":180,"kind":"click"}` |
|  | pick card 190 `{"card":190,"kind":"click"}` |
|  | pick card 110 `{"card":110,"kind":"click"}` |
|  | pick card 350 `{"card":350,"kind":"click"}` |
|  | pick card 270 `{"card":270,"kind":"click"}` |

### Game 913 (recordings/913.json.gz)

Decision 158 (sim step 158), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-320]` | `[]` |

### Game 917 (recordings/917.json.gz)

Decision 32 (sim step 32), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -100 `{"card":-100,"kind":"click"}` |
|  | pick card -110 `{"card":-110,"kind":"click"}` |
|  | pick card -250 `{"card":-250,"kind":"click"}` |
|  | pick card -400 `{"card":-400,"kind":"click"}` |
|  | pick card -130 `{"card":-130,"kind":"click"}` |

### Game 922 (recordings/922.json.gz)

Decision 64 (sim step 64), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 60 `{"card":60,"kind":"click"}` |
|  | pick card 380 `{"card":380,"kind":"click"}` |
|  | pick card 360 `{"card":360,"kind":"click"}` |

### Game 923 (recordings/923.json.gz)

Decision 159 (sim step 159), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-70,-290]` | `[]` |

### Game 931 (recordings/931.json.gz)

Decision 74 (sim step 74), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-80]` | `[]` |

### Game 935 (recordings/935.json.gz)

Decision 162 (sim step 162), Table: table: effect.targets [Life_ActivateTrigger]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-300]` | `[]` |

### Game 936 (recordings/936.json.gz)

Decision 284 (sim step 284), Gap: gap: the engine is at PlayerTurn_Action but the recording is at PlayerTurn_Action

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"actor":0,"phase":"PlayerTurn_Action"}` | `{"actor":1,"phase":"PlayerTurn_Action"}` |

### Game 941 (recordings/941.json.gz)

Decision 124 (sim step 124), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-055":1}` |

### Game 945 (recordings/945.json.gz)

Decision 106 (sim step 106), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-230,-90]` | `[]` |

### Game 952 (recordings/952.json.gz)

Decision 87 (sim step 87), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[290]` | `[]` |

### Game 953 (recordings/953.json.gz)

Decision 28 (sim step 28), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -280 `{"card":-280,"kind":"click"}` |
|  | pick card -110 `{"card":-110,"kind":"click"}` |
|  | pick card -90 `{"card":-90,"kind":"click"}` |

### Game 954 (recordings/954.json.gz)

Decision 43 (sim step 43), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-040":1}` |

### Game 956 (recordings/956.json.gz)

Decision 70 (sim step 70), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[280,90]` | `[]` |

### Game 958 (recordings/958.json.gz)

Decision 44 (sim step 44), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{"OP17-046":1}` | `{"OP17-046":1,"OP17-049":1}` |

### Game 959 (recordings/959.json.gz)

Decision 73 (sim step 73), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -360 `{"card":-360,"kind":"click"}` |
|  | pick card -320 `{"card":-320,"kind":"click"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |
|  | pick card -270 `{"card":-270,"kind":"click"}` |
|  | pick card -370 `{"card":-370,"kind":"click"}` |

### Game 962 (recordings/962.json.gz)

Decision 22 (sim step 22), Reveals: reveals: the cards known in seat 0's hand differ

the cards of seat 0's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-054":1}` |

### Game 963 (recordings/963.json.gz)

Decision 26 (sim step 26), Reveals: reveals: the cards known in seat 1's hand differ

the cards of seat 1's hand the other seat has seen differ

| The recording | The engine |
|---|---|
| `{}` | `{"OP17-055":1}` |

### Game 965 (recordings/965.json.gz)

Decision 149 (sim step 149), Gap: gap: the engine is at PlayerTurn_Action but the recording is at PlayerTurn_Action

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `{"actor":1,"phase":"PlayerTurn_Action"}` | `{"actor":0,"phase":"PlayerTurn_Action"}` |

### Game 972 (recordings/972.json.gz)

Decision 136 (sim step 136), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[90]` | `[]` |

### Game 973 (recordings/973.json.gz)

Decision 166 (sim step 166), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-90,-70]` | `[]` |

### Game 975 (recordings/975.json.gz)

Decision 118 (sim step 118), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-90]` | `[]` |

### Game 976 (recordings/976.json.gz)

Decision 74 (sim step 74), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[70,60]` | `[]` |

### Game 977 (recordings/977.json.gz)

Decision 170 (sim step 170), Table: table: players.trash [Life_ActivateTrigger]

players[0].trash differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[{"cost":1,"don":0,"face_up":true,"id":"OP09-057","power":0,"rested":false,"sick":false,"silenced":false,"uid":450},{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":false,"silenced":false,"uid":410},{"cost":4,"don":0,"face_up":true,"id":"ST25-001","power":5000,"rested":false,"sick":false,"silenced":false,"uid":100},{"cost":4,"don":0,"face_up":true,"id":"OP16-05...` | `[{"cost":1,"don":0,"face_up":true,"id":"OP09-057","power":0,"rested":false,"sick":false,"silenced":false,"uid":450},{"cost":10,"don":0,"face_up":true,"id":"OP09-051","power":12000,"rested":false,"sick":false,"silenced":false,"uid":410},{"cost":4,"don":0,"face_up":true,"id":"ST25-001","power":5000,"rested":false,"sick":false,"silenced":false,"uid":100},{"cost":4,"don":0,"face_up":true,"id":"OP16-05...` |

### Game 978 (recordings/978.json.gz)

Decision 54 (sim step 54), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card 10 `{"card":10,"kind":"click"}` |
|  | pick card 460 `{"card":460,"kind":"click"}` |
|  | pick card 170 `{"card":170,"kind":"click"}` |
|  | pick card 90 `{"card":90,"kind":"click"}` |
|  | pick card 410 `{"card":410,"kind":"click"}` |

### Game 979 (recordings/979.json.gz)

Decision 88 (sim step 88), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -330 `{"card":-330,"kind":"click"}` |
|  | pick card -400 `{"card":-400,"kind":"click"}` |
|  | pick card -240 `{"card":-240,"kind":"click"}` |
|  | pick card -230 `{"card":-230,"kind":"click"}` |
|  | pick card -290 `{"card":-290,"kind":"click"}` |

### Game 982 (recordings/982.json.gz)

Decision 157 (sim step 157), Table: table: players.trash [Life_ActivateTrigger]

players[1].trash differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[{"cost":4,"don":0,"face_up":true,"id":"ST25-001","power":5000,"rested":false,"sick":false,"silenced":false,"uid":-100},{"cost":7,"don":0,"face_up":true,"id":"P-084","power":8000,"rested":false,"sick":false,"silenced":false,"uid":-310},{"cost":6,"don":0,"face_up":true,"id":"OP09-048","power":7000,"rested":false,"sick":false,"silenced":false,"uid":-220},{"cost":6,"don":0,"face_up":true,"id":"OP09-0...` | `[{"cost":4,"don":0,"face_up":true,"id":"ST25-001","power":5000,"rested":false,"sick":false,"silenced":false,"uid":-100},{"cost":7,"don":0,"face_up":true,"id":"P-084","power":8000,"rested":false,"sick":false,"silenced":false,"uid":-310},{"cost":6,"don":0,"face_up":true,"id":"OP09-048","power":7000,"rested":false,"sick":false,"silenced":false,"uid":-220},{"cost":6,"don":0,"face_up":true,"id":"OP09-0...` |

### Game 989 (recordings/989.json.gz)

Decision 28 (sim step 28), Options: options: only the recording has pick the waiting effect of OP17-045 [PlayerTurn_Action]

the recording offers pick the waiting effect of OP17-045 and the engine doesn't (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| pick the waiting effect of ? `{"card":1000000,"kind":"click"}` | the Cancel button `{"button":"Cancel","choice":-1,"kind":"button"}` |
|  | pick card -260 `{"card":-260,"kind":"click"}` |
|  | pick card -10 `{"card":-10,"kind":"click"}` |
|  | pick card -100 `{"card":-100,"kind":"click"}` |
|  | pick card -300 `{"card":-300,"kind":"click"}` |
|  | pick card -380 `{"card":-380,"kind":"click"}` |
|  | pick card -350 `{"card":-350,"kind":"click"}` |
|  | pick card -440 `{"card":-440,"kind":"click"}` |
|  | pick card -250 `{"card":-250,"kind":"click"}` |

### Game 993 (recordings/993.json.gz)

Decision 174 (sim step 174), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[-360]` | `[]` |

### Game 998 (recordings/998.json.gz)

Decision 264 (sim step 264), Table: table: effect.targets [PlayerTurn_Action]

effect.targets differs (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to 6 moves finds no run that reaches the recorded table)

| The recording | The engine |
|---|---|
| `[370]` | `[]` |


## Known differences used

| Id | What | Kind | Status | Times used |
|---|---|---|---|---|
| D001 | Buggy's leader ability offered without 5 DON!! to pay for it | offered_not_allowed | provisional | 0 |
| D002 | Attack offered when the attacker has no target it can reach | offered_not_allowed | provisional | 0 |
| D003 | Ordering looked-at cards put back on the deck | bridge_doesnt_list | provisional | 3160 |
| D004 | Life cards placed right after each player's own mulligan instead of after both | rule_fix | provisional | 1000 |
| D005 | A player whose deck reaches 0 loses at the rule check after each move, not halfway through a step | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D006 | Both decks empty at once: the sim makes seat 0 lose, the rules make both players lose | rule_fix | provisional | 0 |
| D007 | Cancel offered while choosing an attack target | offered_not_allowed | provisional | 0 |
| D008 | The hit Life card is already in hand during the [Trigger] question | rule_fix | provisional | 436 |
| D009 | A Character counter always adds to the card being attacked | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D010 | A [Trigger] card is in the trash while its effect runs, instead of in no area | rule_fix | provisional | 550 |
| D011 | The order question lists effects that can't go first | offered_not_allowed | provisional | 0 |
| D012 | A [When Attacking] effect still resolves after its attacker left the field | rule_fix | provisional | 0 |
| D013 | The owner, not the resolving player, orders the Characters Gravity Blade puts on the deck bottom | rule_fix | provisional | 69 |
| D014 | A can't-attack lock ends at the end of the locked card's owner's turn | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D015 | The sim keeps the sick mark on cards that left the field | rule_fix | provisional | 72864 |
| D016 | A replacement offered that can't be carried out (Kyo with fewer than 2 cards in hand) | offered_not_allowed | provisional | 3 |
| D017 | The remover is the controller of the removing effect, including a step handed to the opponent | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D018 | A second replacement asked for a removal already replaced | offered_not_allowed | provisional | 0 |
| D019 | A battle's power boosts end before the [Trigger] question instead of at the end of the battle | rule_fix | provisional | 134 |
