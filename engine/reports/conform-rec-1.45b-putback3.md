# Replay test report conform-rec-1.45b-putback3

## Summary

We replayed 500 games recorded from the sim through the Rust engine. At every decision the engine had to offer the same options and reach the same table as the recording.

- 487 played all the way through with every difference explained by an entry in `differences.md`.
- 13 stopped where the sim's player left the rules, which an entry says is expected.
- No game stopped at a difference nothing explains.
- 104129 of the 104216 decisions reached matched in full. 0 engine moves were found by searching and could not be compared with anything the sim recorded.
- Known differences were used 56286 times (the last section counts them by entry).

## Games

| Game | Decisions reached | Matched | Excused | Not compared | Result |
|---|---|---|---|---|---|
| 0 | 225 of 225 | 225 | 192 | 0 | ok |
| 1 | 303 of 303 | 303 | 106 | 0 | ok |
| 2 | 124 of 124 | 124 | 55 | 0 | ok |
| 3 | 246 of 246 | 246 | 147 | 0 | ok |
| 4 | 260 of 260 | 260 | 239 | 0 | ok |
| 5 | 282 of 282 | 282 | 230 | 0 | ok |
| 6 | 324 of 324 | 324 | 310 | 0 | ok |
| 7 | 192 of 192 | 192 | 113 | 0 | ok |
| 8 | 322 of 322 | 322 | 270 | 0 | ok |
| 9 | 252 of 252 | 252 | 82 | 0 | ok |
| 10 | 285 of 285 | 285 | 149 | 0 | ok |
| 11 | 297 of 297 | 297 | 279 | 0 | ok |
| 12 | 189 of 189 | 189 | 145 | 0 | ok |
| 13 | 250 of 250 | 250 | 59 | 0 | ok |
| 14 | 208 of 208 | 208 | 85 | 0 | ok |
| 15 | 191 of 191 | 191 | 110 | 0 | ok |
| 16 | 300 of 300 | 300 | 253 | 0 | ok |
| 17 | 79 of 79 | 79 | 1 | 0 | ok |
| 18 | 188 of 188 | 188 | 127 | 0 | ok |
| 19 | 298 of 298 | 297 | 171 | 0 | ok |
| 20 | 156 of 156 | 156 | 98 | 0 | ok |
| 21 | 152 of 152 | 152 | 2 | 0 | ok |
| 22 | 246 of 246 | 246 | 151 | 0 | ok |
| 23 | 139 of 139 | 139 | 97 | 0 | ok |
| 24 | 132 of 132 | 132 | 45 | 0 | ok |
| 25 | 106 of 106 | 106 | 89 | 0 | ok |
| 26 | 218 of 218 | 216 | 152 | 0 | ok |
| 27 | 230 of 230 | 230 | 220 | 0 | ok |
| 28 | 131 of 131 | 131 | 122 | 0 | ok |
| 29 | 150 of 150 | 150 | 137 | 0 | ok |
| 30 | 123 of 123 | 123 | 1 | 0 | ok |
| 31 | 231 of 231 | 231 | 221 | 0 | ok |
| 32 | 228 of 228 | 228 | 98 | 0 | ok |
| 33 | 133 of 133 | 133 | 105 | 0 | ok |
| 34 | 265 of 265 | 265 | 174 | 0 | ok |
| 35 | 213 of 213 | 213 | 28 | 0 | ok |
| 36 | 138 of 138 | 138 | 126 | 0 | ok |
| 37 | 239 of 239 | 239 | 221 | 0 | ok |
| 38 | 259 of 259 | 259 | 237 | 0 | ok |
| 39 | 203 of 203 | 203 | 172 | 0 | ok |
| 40 | 260 of 260 | 260 | 218 | 0 | ok |
| 41 | 223 of 223 | 223 | 90 | 0 | ok |
| 42 | 214 of 225 | 213 | 147 | 0 | left the rules at decision 213 (D020) |
| 43 | 209 of 209 | 209 | 111 | 0 | ok |
| 44 | 161 of 161 | 161 | 111 | 0 | ok |
| 45 | 332 of 332 | 332 | 319 | 0 | ok |
| 46 | 264 of 264 | 264 | 217 | 0 | ok |
| 47 | 138 of 138 | 138 | 63 | 0 | ok |
| 48 | 227 of 227 | 227 | 188 | 0 | ok |
| 49 | 263 of 263 | 263 | 166 | 0 | ok |
| 50 | 196 of 196 | 196 | 14 | 0 | ok |
| 51 | 142 of 142 | 142 | 73 | 0 | ok |
| 52 | 235 of 235 | 235 | 204 | 0 | ok |
| 53 | 258 of 258 | 258 | 162 | 0 | ok |
| 54 | 350 of 350 | 350 | 181 | 0 | ok |
| 55 | 211 of 211 | 211 | 157 | 0 | ok |
| 56 | 161 of 161 | 161 | 1 | 0 | ok |
| 57 | 220 of 220 | 220 | 45 | 0 | ok |
| 58 | 170 of 170 | 170 | 48 | 0 | ok |
| 59 | 173 of 173 | 173 | 120 | 0 | ok |
| 60 | 232 of 232 | 232 | 192 | 0 | ok |
| 61 | 114 of 114 | 114 | 81 | 0 | ok |
| 62 | 311 of 311 | 311 | 292 | 0 | ok |
| 63 | 280 of 280 | 280 | 148 | 0 | ok |
| 64 | 318 of 318 | 315 | 241 | 0 | ok |
| 65 | 292 of 292 | 292 | 174 | 0 | ok |
| 66 | 184 of 184 | 184 | 161 | 0 | ok |
| 67 | 255 of 255 | 255 | 160 | 0 | ok |
| 68 | 161 of 161 | 161 | 114 | 0 | ok |
| 69 | 177 of 177 | 177 | 1 | 0 | ok |
| 70 | 175 of 175 | 175 | 81 | 0 | ok |
| 71 | 225 of 225 | 225 | 152 | 0 | ok |
| 72 | 236 of 236 | 236 | 81 | 0 | ok |
| 73 | 210 of 210 | 210 | 80 | 0 | ok |
| 74 | 166 of 166 | 166 | 19 | 0 | ok |
| 75 | 243 of 243 | 243 | 216 | 0 | ok |
| 76 | 213 of 213 | 213 | 157 | 0 | ok |
| 77 | 170 of 170 | 170 | 65 | 0 | ok |
| 78 | 282 of 282 | 282 | 203 | 0 | ok |
| 79 | 217 of 217 | 217 | 138 | 0 | ok |
| 80 | 145 of 145 | 145 | 108 | 0 | ok |
| 81 | 138 of 138 | 138 | 75 | 0 | ok |
| 82 | 151 of 151 | 151 | 71 | 0 | ok |
| 83 | 245 of 245 | 245 | 132 | 0 | ok |
| 84 | 237 of 237 | 237 | 187 | 0 | ok |
| 85 | 335 of 335 | 335 | 246 | 0 | ok |
| 86 | 189 of 189 | 189 | 119 | 0 | ok |
| 87 | 122 of 234 | 121 | 79 | 0 | left the rules at decision 121 (D020) |
| 88 | 316 of 316 | 316 | 224 | 0 | ok |
| 89 | 215 of 215 | 215 | 154 | 0 | ok |
| 90 | 162 of 162 | 162 | 149 | 0 | ok |
| 91 | 161 of 177 | 157 | 92 | 0 | left the rules at decision 160 (D020) |
| 92 | 267 of 267 | 267 | 131 | 0 | ok |
| 93 | 197 of 197 | 197 | 116 | 0 | ok |
| 94 | 156 of 156 | 156 | 96 | 0 | ok |
| 95 | 290 of 290 | 290 | 1 | 0 | ok |
| 96 | 148 of 148 | 148 | 1 | 0 | ok |
| 97 | 188 of 188 | 188 | 129 | 0 | ok |
| 98 | 164 of 164 | 164 | 67 | 0 | ok |
| 99 | 133 of 163 | 132 | 2 | 0 | left the rules at decision 132 (D020) |
| 100 | 267 of 267 | 267 | 101 | 0 | ok |
| 101 | 248 of 248 | 248 | 83 | 0 | ok |
| 102 | 204 of 204 | 204 | 172 | 0 | ok |
| 103 | 228 of 228 | 228 | 186 | 0 | ok |
| 104 | 264 of 264 | 261 | 83 | 0 | ok |
| 105 | 209 of 209 | 209 | 127 | 0 | ok |
| 106 | 166 of 166 | 166 | 159 | 0 | ok |
| 107 | 190 of 190 | 190 | 120 | 0 | ok |
| 108 | 241 of 241 | 241 | 200 | 0 | ok |
| 109 | 208 of 208 | 208 | 168 | 0 | ok |
| 110 | 288 of 288 | 288 | 212 | 0 | ok |
| 111 | 287 of 287 | 287 | 243 | 0 | ok |
| 112 | 347 of 347 | 347 | 332 | 0 | ok |
| 113 | 159 of 159 | 159 | 95 | 0 | ok |
| 114 | 315 of 315 | 315 | 240 | 0 | ok |
| 115 | 199 of 199 | 199 | 43 | 0 | ok |
| 116 | 117 of 149 | 116 | 7 | 0 | left the rules at decision 116 (D020) |
| 117 | 259 of 259 | 259 | 247 | 0 | ok |
| 118 | 201 of 201 | 201 | 114 | 0 | ok |
| 119 | 167 of 167 | 167 | 96 | 0 | ok |
| 120 | 310 of 310 | 310 | 221 | 0 | ok |
| 121 | 369 of 369 | 369 | 9 | 0 | ok |
| 122 | 216 of 216 | 216 | 198 | 0 | ok |
| 123 | 241 of 241 | 241 | 177 | 0 | ok |
| 124 | 99 of 99 | 99 | 42 | 0 | ok |
| 125 | 223 of 223 | 223 | 120 | 0 | ok |
| 126 | 160 of 160 | 160 | 122 | 0 | ok |
| 127 | 126 of 126 | 126 | 48 | 0 | ok |
| 128 | 201 of 201 | 198 | 71 | 0 | ok |
| 129 | 176 of 176 | 176 | 127 | 0 | ok |
| 130 | 218 of 218 | 218 | 81 | 0 | ok |
| 131 | 171 of 171 | 171 | 112 | 0 | ok |
| 132 | 271 of 271 | 271 | 212 | 0 | ok |
| 133 | 163 of 163 | 161 | 145 | 0 | ok |
| 134 | 187 of 187 | 187 | 127 | 0 | ok |
| 135 | 255 of 255 | 255 | 171 | 0 | ok |
| 136 | 197 of 197 | 197 | 191 | 0 | ok |
| 137 | 348 of 348 | 348 | 239 | 0 | ok |
| 138 | 116 of 116 | 116 | 90 | 0 | ok |
| 139 | 230 of 230 | 230 | 177 | 0 | ok |
| 140 | 362 of 362 | 362 | 264 | 0 | ok |
| 141 | 231 of 231 | 231 | 167 | 0 | ok |
| 142 | 209 of 209 | 209 | 156 | 0 | ok |
| 143 | 242 of 242 | 242 | 154 | 0 | ok |
| 144 | 302 of 302 | 298 | 256 | 0 | ok |
| 145 | 148 of 148 | 148 | 69 | 0 | ok |
| 146 | 159 of 159 | 159 | 52 | 0 | ok |
| 147 | 196 of 196 | 196 | 126 | 0 | ok |
| 148 | 208 of 208 | 208 | 173 | 0 | ok |
| 149 | 89 of 236 | 88 | 13 | 0 | left the rules at decision 88 (D020) |
| 150 | 234 of 234 | 234 | 124 | 0 | ok |
| 151 | 281 of 281 | 281 | 157 | 0 | ok |
| 152 | 206 of 206 | 204 | 170 | 0 | ok |
| 153 | 210 of 210 | 210 | 170 | 0 | ok |
| 154 | 290 of 290 | 290 | 208 | 0 | ok |
| 155 | 129 of 129 | 129 | 62 | 0 | ok |
| 156 | 367 of 367 | 367 | 295 | 0 | ok |
| 157 | 182 of 182 | 182 | 129 | 0 | ok |
| 158 | 331 of 331 | 331 | 246 | 0 | ok |
| 159 | 234 of 234 | 234 | 78 | 0 | ok |
| 160 | 258 of 258 | 258 | 171 | 0 | ok |
| 161 | 153 of 153 | 153 | 81 | 0 | ok |
| 162 | 261 of 261 | 261 | 226 | 0 | ok |
| 163 | 215 of 215 | 215 | 201 | 0 | ok |
| 164 | 279 of 279 | 279 | 147 | 0 | ok |
| 165 | 382 of 382 | 382 | 213 | 0 | ok |
| 166 | 139 of 139 | 139 | 32 | 0 | ok |
| 167 | 105 of 105 | 105 | 94 | 0 | ok |
| 168 | 196 of 196 | 196 | 185 | 0 | ok |
| 169 | 222 of 222 | 222 | 151 | 0 | ok |
| 170 | 153 of 153 | 153 | 54 | 0 | ok |
| 171 | 196 of 196 | 196 | 148 | 0 | ok |
| 172 | 260 of 260 | 260 | 153 | 0 | ok |
| 173 | 150 of 150 | 150 | 88 | 0 | ok |
| 174 | 119 of 119 | 119 | 1 | 0 | ok |
| 175 | 228 of 228 | 228 | 101 | 0 | ok |
| 176 | 58 of 58 | 58 | 1 | 0 | ok |
| 177 | 179 of 179 | 179 | 158 | 0 | ok |
| 178 | 262 of 262 | 262 | 192 | 0 | ok |
| 179 | 179 of 179 | 179 | 7 | 0 | ok |
| 180 | 178 of 178 | 178 | 103 | 0 | ok |
| 181 | 165 of 165 | 165 | 84 | 0 | ok |
| 182 | 224 of 224 | 224 | 163 | 0 | ok |
| 183 | 224 of 224 | 221 | 32 | 0 | ok |
| 184 | 262 of 262 | 260 | 201 | 0 | ok |
| 185 | 327 of 327 | 327 | 305 | 0 | ok |
| 186 | 306 of 306 | 306 | 225 | 0 | ok |
| 187 | 162 of 162 | 161 | 150 | 0 | ok |
| 188 | 59 of 237 | 58 | 2 | 0 | left the rules at decision 58 (D020) |
| 189 | 167 of 167 | 167 | 128 | 0 | ok |
| 190 | 220 of 220 | 220 | 140 | 0 | ok |
| 191 | 120 of 120 | 120 | 2 | 0 | ok |
| 192 | 204 of 204 | 204 | 67 | 0 | ok |
| 193 | 170 of 170 | 170 | 138 | 0 | ok |
| 194 | 55 of 55 | 55 | 1 | 0 | ok |
| 195 | 193 of 193 | 193 | 172 | 0 | ok |
| 196 | 228 of 228 | 228 | 80 | 0 | ok |
| 197 | 308 of 308 | 308 | 284 | 0 | ok |
| 198 | 267 of 267 | 267 | 200 | 0 | ok |
| 199 | 307 of 307 | 307 | 241 | 0 | ok |
| 200 | 129 of 129 | 129 | 99 | 0 | ok |
| 201 | 259 of 259 | 259 | 127 | 0 | ok |
| 202 | 214 of 214 | 214 | 132 | 0 | ok |
| 203 | 151 of 151 | 151 | 1 | 0 | ok |
| 204 | 228 of 228 | 228 | 133 | 0 | ok |
| 205 | 180 of 180 | 180 | 138 | 0 | ok |
| 206 | 164 of 164 | 164 | 119 | 0 | ok |
| 207 | 139 of 139 | 139 | 1 | 0 | ok |
| 208 | 108 of 108 | 108 | 36 | 0 | ok |
| 209 | 180 of 180 | 180 | 157 | 0 | ok |
| 210 | 253 of 253 | 253 | 2 | 0 | ok |
| 211 | 294 of 294 | 294 | 275 | 0 | ok |
| 212 | 231 of 231 | 231 | 205 | 0 | ok |
| 213 | 158 of 223 | 157 | 124 | 0 | left the rules at decision 157 (D020) |
| 214 | 225 of 225 | 225 | 3 | 0 | ok |
| 215 | 271 of 271 | 271 | 69 | 0 | ok |
| 216 | 167 of 167 | 167 | 63 | 0 | ok |
| 217 | 159 of 159 | 159 | 151 | 0 | ok |
| 218 | 242 of 242 | 242 | 134 | 0 | ok |
| 219 | 144 of 255 | 143 | 81 | 0 | left the rules at decision 143 (D020) |
| 220 | 156 of 156 | 156 | 1 | 0 | ok |
| 221 | 244 of 244 | 244 | 197 | 0 | ok |
| 222 | 273 of 273 | 273 | 264 | 0 | ok |
| 223 | 273 of 273 | 273 | 243 | 0 | ok |
| 224 | 245 of 245 | 245 | 173 | 0 | ok |
| 225 | 241 of 241 | 241 | 101 | 0 | ok |
| 226 | 316 of 316 | 316 | 280 | 0 | ok |
| 227 | 308 of 308 | 308 | 281 | 0 | ok |
| 228 | 210 of 210 | 210 | 76 | 0 | ok |
| 229 | 177 of 177 | 177 | 156 | 0 | ok |
| 230 | 204 of 204 | 204 | 131 | 0 | ok |
| 231 | 153 of 153 | 153 | 108 | 0 | ok |
| 232 | 225 of 225 | 225 | 189 | 0 | ok |
| 233 | 226 of 226 | 226 | 197 | 0 | ok |
| 234 | 147 of 147 | 147 | 95 | 0 | ok |
| 235 | 343 of 343 | 343 | 262 | 0 | ok |
| 236 | 183 of 183 | 183 | 56 | 0 | ok |
| 237 | 180 of 180 | 180 | 108 | 0 | ok |
| 238 | 318 of 318 | 318 | 209 | 0 | ok |
| 239 | 63 of 63 | 63 | 1 | 0 | ok |
| 240 | 209 of 209 | 209 | 1 | 0 | ok |
| 241 | 192 of 192 | 192 | 83 | 0 | ok |
| 242 | 153 of 153 | 153 | 1 | 0 | ok |
| 243 | 227 of 227 | 227 | 216 | 0 | ok |
| 244 | 181 of 181 | 181 | 146 | 0 | ok |
| 245 | 315 of 315 | 315 | 296 | 0 | ok |
| 246 | 96 of 96 | 96 | 6 | 0 | ok |
| 247 | 262 of 262 | 259 | 162 | 0 | ok |
| 248 | 105 of 105 | 105 | 86 | 0 | ok |
| 249 | 254 of 254 | 254 | 226 | 0 | ok |
| 250 | 212 of 212 | 210 | 155 | 0 | ok |
| 251 | 214 of 214 | 214 | 4 | 0 | ok |
| 252 | 160 of 160 | 160 | 1 | 0 | ok |
| 253 | 216 of 216 | 216 | 34 | 0 | ok |
| 254 | 234 of 234 | 234 | 123 | 0 | ok |
| 255 | 178 of 178 | 178 | 17 | 0 | ok |
| 256 | 115 of 115 | 115 | 6 | 0 | ok |
| 257 | 183 of 183 | 183 | 33 | 0 | ok |
| 258 | 275 of 275 | 275 | 212 | 0 | ok |
| 259 | 129 of 129 | 129 | 5 | 0 | ok |
| 260 | 151 of 151 | 151 | 100 | 0 | ok |
| 261 | 160 of 160 | 160 | 5 | 0 | ok |
| 262 | 255 of 255 | 255 | 145 | 0 | ok |
| 263 | 209 of 209 | 209 | 144 | 0 | ok |
| 264 | 152 of 152 | 152 | 5 | 0 | ok |
| 265 | 227 of 227 | 227 | 151 | 0 | ok |
| 266 | 225 of 225 | 225 | 182 | 0 | ok |
| 267 | 271 of 271 | 271 | 113 | 0 | ok |
| 268 | 210 of 210 | 205 | 17 | 0 | ok |
| 269 | 236 of 236 | 234 | 128 | 0 | ok |
| 270 | 262 of 262 | 262 | 203 | 0 | ok |
| 271 | 297 of 297 | 295 | 209 | 0 | ok |
| 272 | 231 of 231 | 231 | 146 | 0 | ok |
| 273 | 184 of 184 | 184 | 129 | 0 | ok |
| 274 | 234 of 234 | 234 | 186 | 0 | ok |
| 275 | 201 of 201 | 201 | 201 | 0 | ok |
| 276 | 253 of 253 | 253 | 150 | 0 | ok |
| 277 | 299 of 299 | 299 | 254 | 0 | ok |
| 278 | 226 of 226 | 226 | 25 | 0 | ok |
| 279 | 224 of 224 | 224 | 190 | 0 | ok |
| 280 | 253 of 253 | 253 | 134 | 0 | ok |
| 281 | 235 of 235 | 235 | 1 | 0 | ok |
| 282 | 247 of 247 | 247 | 139 | 0 | ok |
| 283 | 227 of 227 | 227 | 30 | 0 | ok |
| 284 | 201 of 201 | 201 | 162 | 0 | ok |
| 285 | 253 of 253 | 253 | 64 | 0 | ok |
| 286 | 231 of 231 | 231 | 1 | 0 | ok |
| 287 | 258 of 258 | 258 | 154 | 0 | ok |
| 288 | 140 of 140 | 140 | 62 | 0 | ok |
| 289 | 299 of 299 | 299 | 236 | 0 | ok |
| 290 | 253 of 253 | 253 | 140 | 0 | ok |
| 291 | 222 of 222 | 222 | 175 | 0 | ok |
| 292 | 77 of 210 | 76 | 10 | 0 | left the rules at decision 76 (D020) |
| 293 | 163 of 163 | 163 | 136 | 0 | ok |
| 294 | 259 of 259 | 259 | 6 | 0 | ok |
| 295 | 262 of 262 | 262 | 92 | 0 | ok |
| 296 | 100 of 173 | 99 | 39 | 0 | left the rules at decision 99 (D020) |
| 297 | 188 of 188 | 188 | 145 | 0 | ok |
| 298 | 221 of 221 | 221 | 96 | 0 | ok |
| 299 | 206 of 206 | 206 | 1 | 0 | ok |
| 300 | 225 of 225 | 225 | 126 | 0 | ok |
| 301 | 128 of 128 | 128 | 14 | 0 | ok |
| 302 | 145 of 145 | 145 | 74 | 0 | ok |
| 303 | 243 of 243 | 242 | 168 | 0 | ok |
| 304 | 223 of 223 | 223 | 3 | 0 | ok |
| 305 | 282 of 282 | 282 | 78 | 0 | ok |
| 306 | 189 of 189 | 189 | 69 | 0 | ok |
| 307 | 255 of 255 | 255 | 136 | 0 | ok |
| 308 | 192 of 192 | 192 | 117 | 0 | ok |
| 309 | 228 of 228 | 228 | 77 | 0 | ok |
| 310 | 240 of 240 | 240 | 16 | 0 | ok |
| 311 | 208 of 208 | 208 | 42 | 0 | ok |
| 312 | 167 of 167 | 167 | 145 | 0 | ok |
| 313 | 152 of 152 | 152 | 65 | 0 | ok |
| 314 | 197 of 197 | 197 | 42 | 0 | ok |
| 315 | 221 of 221 | 221 | 1 | 0 | ok |
| 316 | 252 of 252 | 252 | 175 | 0 | ok |
| 317 | 225 of 225 | 225 | 184 | 0 | ok |
| 318 | 218 of 218 | 218 | 131 | 0 | ok |
| 319 | 163 of 163 | 163 | 103 | 0 | ok |
| 320 | 291 of 291 | 291 | 218 | 0 | ok |
| 321 | 219 of 219 | 219 | 89 | 0 | ok |
| 322 | 227 of 227 | 227 | 145 | 0 | ok |
| 323 | 214 of 214 | 214 | 109 | 0 | ok |
| 324 | 159 of 159 | 159 | 1 | 0 | ok |
| 325 | 166 of 166 | 166 | 1 | 0 | ok |
| 326 | 198 of 198 | 198 | 42 | 0 | ok |
| 327 | 129 of 129 | 129 | 89 | 0 | ok |
| 328 | 163 of 163 | 163 | 145 | 0 | ok |
| 329 | 199 of 199 | 199 | 1 | 0 | ok |
| 330 | 149 of 149 | 149 | 92 | 0 | ok |
| 331 | 192 of 192 | 192 | 113 | 0 | ok |
| 332 | 166 of 166 | 166 | 1 | 0 | ok |
| 333 | 195 of 195 | 194 | 2 | 0 | ok |
| 334 | 209 of 209 | 209 | 114 | 0 | ok |
| 335 | 266 of 266 | 266 | 140 | 0 | ok |
| 336 | 167 of 167 | 167 | 127 | 0 | ok |
| 337 | 199 of 199 | 199 | 1 | 0 | ok |
| 338 | 203 of 203 | 203 | 96 | 0 | ok |
| 339 | 193 of 193 | 193 | 122 | 0 | ok |
| 340 | 226 of 226 | 226 | 151 | 0 | ok |
| 341 | 231 of 231 | 231 | 102 | 0 | ok |
| 342 | 175 of 175 | 175 | 158 | 0 | ok |
| 343 | 263 of 263 | 263 | 146 | 0 | ok |
| 344 | 226 of 226 | 226 | 191 | 0 | ok |
| 345 | 188 of 188 | 188 | 148 | 0 | ok |
| 346 | 238 of 238 | 238 | 118 | 0 | ok |
| 347 | 132 of 132 | 132 | 80 | 0 | ok |
| 348 | 198 of 198 | 198 | 179 | 0 | ok |
| 349 | 180 of 180 | 180 | 14 | 0 | ok |
| 350 | 315 of 315 | 315 | 261 | 0 | ok |
| 351 | 151 of 151 | 151 | 19 | 0 | ok |
| 352 | 162 of 162 | 162 | 9 | 0 | ok |
| 353 | 253 of 253 | 253 | 6 | 0 | ok |
| 354 | 252 of 252 | 252 | 15 | 0 | ok |
| 355 | 212 of 212 | 212 | 43 | 0 | ok |
| 356 | 245 of 245 | 245 | 170 | 0 | ok |
| 357 | 216 of 216 | 216 | 124 | 0 | ok |
| 358 | 237 of 237 | 237 | 6 | 0 | ok |
| 359 | 215 of 215 | 215 | 187 | 0 | ok |
| 360 | 255 of 255 | 255 | 75 | 0 | ok |
| 361 | 148 of 148 | 148 | 1 | 0 | ok |
| 362 | 198 of 198 | 198 | 144 | 0 | ok |
| 363 | 210 of 210 | 210 | 141 | 0 | ok |
| 364 | 293 of 293 | 293 | 241 | 0 | ok |
| 365 | 267 of 267 | 267 | 216 | 0 | ok |
| 366 | 290 of 290 | 289 | 86 | 0 | ok |
| 367 | 101 of 101 | 101 | 1 | 0 | ok |
| 368 | 253 of 253 | 253 | 235 | 0 | ok |
| 369 | 181 of 181 | 181 | 109 | 0 | ok |
| 370 | 150 of 150 | 150 | 95 | 0 | ok |
| 371 | 192 of 192 | 192 | 106 | 0 | ok |
| 372 | 127 of 127 | 127 | 13 | 0 | ok |
| 373 | 247 of 247 | 245 | 10 | 0 | ok |
| 374 | 175 of 175 | 175 | 59 | 0 | ok |
| 375 | 195 of 195 | 195 | 144 | 0 | ok |
| 376 | 218 of 218 | 218 | 51 | 0 | ok |
| 377 | 191 of 191 | 191 | 4 | 0 | ok |
| 378 | 194 of 194 | 194 | 1 | 0 | ok |
| 379 | 137 of 186 | 136 | 74 | 0 | left the rules at decision 136 (D020) |
| 380 | 215 of 215 | 215 | 1 | 0 | ok |
| 381 | 140 of 140 | 140 | 91 | 0 | ok |
| 382 | 169 of 169 | 169 | 83 | 0 | ok |
| 383 | 129 of 129 | 129 | 67 | 0 | ok |
| 384 | 175 of 175 | 175 | 102 | 0 | ok |
| 385 | 175 of 175 | 175 | 45 | 0 | ok |
| 386 | 291 of 291 | 289 | 268 | 0 | ok |
| 387 | 258 of 258 | 256 | 39 | 0 | ok |
| 388 | 264 of 264 | 264 | 121 | 0 | ok |
| 389 | 249 of 249 | 249 | 186 | 0 | ok |
| 390 | 194 of 194 | 194 | 103 | 0 | ok |
| 391 | 201 of 201 | 201 | 66 | 0 | ok |
| 392 | 221 of 221 | 219 | 201 | 0 | ok |
| 393 | 183 of 183 | 183 | 80 | 0 | ok |
| 394 | 156 of 156 | 156 | 76 | 0 | ok |
| 395 | 181 of 181 | 181 | 159 | 0 | ok |
| 396 | 236 of 236 | 236 | 213 | 0 | ok |
| 397 | 168 of 168 | 168 | 5 | 0 | ok |
| 398 | 188 of 188 | 187 | 76 | 0 | ok |
| 399 | 199 of 199 | 199 | 172 | 0 | ok |
| 400 | 194 of 194 | 194 | 1 | 0 | ok |
| 401 | 224 of 224 | 224 | 184 | 0 | ok |
| 402 | 210 of 210 | 210 | 6 | 0 | ok |
| 403 | 129 of 129 | 129 | 5 | 0 | ok |
| 404 | 226 of 226 | 226 | 129 | 0 | ok |
| 405 | 183 of 183 | 183 | 1 | 0 | ok |
| 406 | 310 of 310 | 310 | 239 | 0 | ok |
| 407 | 162 of 162 | 162 | 1 | 0 | ok |
| 408 | 163 of 163 | 163 | 110 | 0 | ok |
| 409 | 236 of 236 | 231 | 70 | 0 | ok |
| 410 | 243 of 243 | 243 | 1 | 0 | ok |
| 411 | 178 of 178 | 178 | 1 | 0 | ok |
| 412 | 158 of 158 | 158 | 6 | 0 | ok |
| 413 | 235 of 235 | 235 | 101 | 0 | ok |
| 414 | 229 of 229 | 229 | 178 | 0 | ok |
| 415 | 186 of 186 | 186 | 25 | 0 | ok |
| 416 | 173 of 173 | 173 | 71 | 0 | ok |
| 417 | 208 of 208 | 208 | 172 | 0 | ok |
| 418 | 257 of 257 | 254 | 95 | 0 | ok |
| 419 | 171 of 171 | 171 | 6 | 0 | ok |
| 420 | 153 of 153 | 153 | 104 | 0 | ok |
| 421 | 186 of 186 | 186 | 64 | 0 | ok |
| 422 | 213 of 213 | 213 | 139 | 0 | ok |
| 423 | 268 of 268 | 268 | 185 | 0 | ok |
| 424 | 196 of 196 | 196 | 120 | 0 | ok |
| 425 | 258 of 258 | 258 | 53 | 0 | ok |
| 426 | 198 of 198 | 198 | 4 | 0 | ok |
| 427 | 168 of 168 | 168 | 1 | 0 | ok |
| 428 | 240 of 240 | 240 | 219 | 0 | ok |
| 429 | 235 of 235 | 235 | 92 | 0 | ok |
| 430 | 171 of 171 | 171 | 13 | 0 | ok |
| 431 | 180 of 180 | 180 | 62 | 0 | ok |
| 432 | 206 of 206 | 206 | 135 | 0 | ok |
| 433 | 255 of 255 | 252 | 197 | 0 | ok |
| 434 | 213 of 213 | 211 | 157 | 0 | ok |
| 435 | 181 of 181 | 181 | 65 | 0 | ok |
| 436 | 263 of 263 | 263 | 143 | 0 | ok |
| 437 | 292 of 292 | 292 | 113 | 0 | ok |
| 438 | 193 of 193 | 193 | 1 | 0 | ok |
| 439 | 209 of 209 | 209 | 63 | 0 | ok |
| 440 | 206 of 206 | 206 | 45 | 0 | ok |
| 441 | 201 of 201 | 201 | 6 | 0 | ok |
| 442 | 132 of 132 | 132 | 38 | 0 | ok |
| 443 | 250 of 250 | 250 | 27 | 0 | ok |
| 444 | 149 of 149 | 149 | 110 | 0 | ok |
| 445 | 220 of 220 | 220 | 193 | 0 | ok |
| 446 | 225 of 225 | 225 | 184 | 0 | ok |
| 447 | 159 of 159 | 159 | 75 | 0 | ok |
| 448 | 211 of 211 | 211 | 108 | 0 | ok |
| 449 | 209 of 209 | 209 | 124 | 0 | ok |
| 450 | 126 of 126 | 126 | 9 | 0 | ok |
| 451 | 166 of 166 | 166 | 132 | 0 | ok |
| 452 | 243 of 243 | 243 | 102 | 0 | ok |
| 453 | 185 of 185 | 185 | 118 | 0 | ok |
| 454 | 192 of 192 | 192 | 9 | 0 | ok |
| 455 | 207 of 207 | 207 | 128 | 0 | ok |
| 456 | 155 of 155 | 155 | 114 | 0 | ok |
| 457 | 195 of 195 | 195 | 152 | 0 | ok |
| 458 | 263 of 263 | 261 | 91 | 0 | ok |
| 459 | 222 of 222 | 222 | 51 | 0 | ok |
| 460 | 246 of 246 | 246 | 39 | 0 | ok |
| 461 | 205 of 205 | 205 | 152 | 0 | ok |
| 462 | 184 of 184 | 182 | 116 | 0 | ok |
| 463 | 151 of 151 | 151 | 48 | 0 | ok |
| 464 | 116 of 116 | 116 | 48 | 0 | ok |
| 465 | 142 of 142 | 142 | 119 | 0 | ok |
| 466 | 196 of 196 | 196 | 30 | 0 | ok |
| 467 | 213 of 213 | 213 | 197 | 0 | ok |
| 468 | 174 of 174 | 174 | 100 | 0 | ok |
| 469 | 140 of 140 | 140 | 95 | 0 | ok |
| 470 | 181 of 181 | 181 | 108 | 0 | ok |
| 471 | 131 of 131 | 131 | 92 | 0 | ok |
| 472 | 224 of 224 | 224 | 138 | 0 | ok |
| 473 | 217 of 217 | 217 | 130 | 0 | ok |
| 474 | 257 of 257 | 257 | 139 | 0 | ok |
| 475 | 208 of 208 | 208 | 66 | 0 | ok |
| 476 | 221 of 221 | 221 | 4 | 0 | ok |
| 477 | 141 of 141 | 141 | 43 | 0 | ok |
| 478 | 179 of 179 | 179 | 67 | 0 | ok |
| 479 | 183 of 183 | 183 | 34 | 0 | ok |
| 480 | 162 of 162 | 162 | 80 | 0 | ok |
| 481 | 185 of 185 | 185 | 9 | 0 | ok |
| 482 | 213 of 213 | 213 | 69 | 0 | ok |
| 483 | 151 of 151 | 151 | 54 | 0 | ok |
| 484 | 246 of 246 | 246 | 75 | 0 | ok |
| 485 | 177 of 177 | 177 | 124 | 0 | ok |
| 486 | 244 of 244 | 244 | 1 | 0 | ok |
| 487 | 144 of 144 | 144 | 83 | 0 | ok |
| 488 | 157 of 181 | 156 | 107 | 0 | left the rules at decision 156 (D020) |
| 489 | 182 of 182 | 182 | 95 | 0 | ok |
| 490 | 201 of 201 | 201 | 58 | 0 | ok |
| 491 | 166 of 166 | 166 | 1 | 0 | ok |
| 492 | 208 of 208 | 208 | 1 | 0 | ok |
| 493 | 245 of 245 | 245 | 190 | 0 | ok |
| 494 | 188 of 188 | 186 | 25 | 0 | ok |
| 495 | 278 of 278 | 278 | 1 | 0 | ok |
| 496 | 141 of 141 | 141 | 1 | 0 | ok |
| 497 | 166 of 166 | 166 | 99 | 0 | ok |
| 498 | 171 of 171 | 171 | 71 | 0 | ok |
| 499 | 209 of 209 | 209 | 143 | 0 | ok |

## Why games failed

No game failed.

## First difference in each failed game

None.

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
| D008 | The hit Life card is already in hand during the [Trigger] question | rule_fix | provisional | 254 |
| D009 | A Character counter always adds to the card being attacked | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D010 | A [Trigger] card is in the trash while its effect runs, instead of in no area | rule_fix | provisional | 582 |
| D011 | The order question lists effects that can't go first | offered_not_allowed | provisional | 0 |
| D012 | A [When Attacking] effect still resolves after its attacker left the field | rule_fix | provisional | 0 |
| D013 | The owner, not the resolving player, orders the Characters Gravity Blade puts on the deck bottom | rule_fix | provisional | 68 |
| D014 | A can't-attack lock ends at the end of the locked card's owner's turn | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D015 | The sim keeps the sick mark on cards that left the field | rule_fix | provisional | 54727 |
| D016 | A replacement offered that can't be carried out (Kyo with fewer than 2 cards in hand) | offered_not_allowed | provisional | 25 |
| D017 | The remover is the controller of the removing effect, including a step handed to the opponent | reading | provisional | excuses nothing (a reading for Zach to confirm) |
| D018 | A second replacement asked for a removal already replaced | offered_not_allowed | provisional | 10 |
| D019 | A battle's power boosts end before the [Trigger] question instead of at the end of the battle | rule_fix | provisional | 106 |
| D020 | A second replacement carried out for a removal already replaced | left_rules | provisional | 13 |
| D021 | A decision recorded after a player's deck has run out | picked_no_effect | provisional | 0 |
| D022 | The battle ends while a replacement for a [Trigger]'s removal still waits | rule_fix | provisional | 1 |
| D023 | A just-played Character stays marked sick until its owner's next turn starts, as in the sim | reading | provisional | excuses nothing (a reading for Zach to confirm) |
