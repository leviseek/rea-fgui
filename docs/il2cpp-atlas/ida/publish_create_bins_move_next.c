/* line: 0, address: 0x180368c30 */ // local variable allocation has failed, the output may be wrong!
/* line: 1 */ __int64 __fastcall sub_180368C30(
/* line: 2 */         __int64 a1,
/* line: 3 */         __int64 a2,
/* line: 4 */         __int64 a3,
/* line: 5 */         __int64 a4,
/* line: 6 */         __int64 a5,
/* line: 7 */         __int64 a6,
/* line: 8 */         __int64 a7,
/* line: 9 */         __int64 a8,
/* line: 10 */         __int64 a9,
/* line: 11 */         __int64 a10,
/* line: 12 */         int a11,
/* line: 13 */         _QWORD *a12,
/* line: 14 */         __int64 a13,
/* line: 15 */         __int64 a14,
/* line: 16 */         __int64 a15,
/* line: 17 */         __int64 a16,
/* line: 18 */         int a17,
/* line: 19 */         __int64 a18,
/* line: 20 */         int *a19,
/* line: 21 */         __int64 a20,
/* line: 22 */         __int64 a21,
/* line: 23 */         __int64 a22,
/* line: 24 */         __int64 a23,
/* line: 25 */         __int64 a24,
/* line: 26 */         __int64 a25,
/* line: 27 */         __int64 a26,
/* line: 28 */         _QWORD *a27,
/* line: 29 */         __int64 a28,
/* line: 30 */         __int64 a29,
/* line: 31 */         __int64 a30,
/* line: 32 */         char *a31,
/* line: 33 */         __int64 *a32,
/* line: 34 */         char *a33,
/* line: 35 */         __int64 *a34,
/* line: 36 */         __int64 a35,
/* line: 37 */         __int64 a36,
/* line: 38 */         __int64 a37,
/* line: 39 */         __int64 a38,
/* line: 40 */         __int64 a39,
/* line: 41 */         __int64 a40,
/* line: 42 */         __int64 a41,
/* line: 43 */         __int64 a42,
/* line: 44 */         __int64 a43,
/* line: 45 */         __int64 a44,
/* line: 46 */         __int64 a45,
/* line: 47 */         __int64 a46,
/* line: 48 */         __int64 a47,
/* line: 49 */         __int64 a48,
/* line: 50 */         __int64 a49,
/* line: 51 */         __int64 a50,
/* line: 52 */         __int64 a51,
/* line: 53 */         __int64 a52,
/* line: 54 */         __int64 a53,
/* line: 55 */         __int64 a54,
/* line: 56 */         __int64 a55,
/* line: 57 */         __int64 a56,
/* line: 58 */         __int64 a57,
/* line: 59 */         char a58,
/* line: 60 */         char a59)
/* line: 61 */ {
/* line: 62 */   _QWORD *v60; // r15
/* line: 63 */   __int64 v61; // rax
/* line: 64 */   int v62; // eax
/* line: 65 */   __int64 v63; // rbx
/* line: 66 */   __int64 v64; // rbx
/* line: 67 */   __int64 v65; // rdx
/* line: 68 */   __int64 v66; // r8
/* line: 69 */   __int64 v67; // rcx
/* line: 70 */   __int64 v68; // rdx
/* line: 71 */   __int64 v69; // rcx
/* line: 72 */   __int64 v70; // r8
/* line: 73 */   __int64 v71; // rbx
/* line: 74 */   __int64 v72; // rcx
/* line: 75 */   __int64 v73; // rax
/* line: 76 */   __int64 v74; // rdx
/* line: 77 */   __int64 v75; // rcx
/* line: 78 */   __int64 v76; // r8
/* line: 79 */   __int64 v77; // rdx
/* line: 80 */   __int64 v78; // rcx
/* line: 81 */   __int64 v79; // r8
/* line: 82 */   __int64 v80; // rax
/* line: 83 */   __int64 v81; // rcx
/* line: 84 */   int v82; // edi
/* line: 85 */   __int64 v83; // rcx
/* line: 86 */   __int64 v84; // rax
/* line: 87 */   __int64 v85; // rdx
/* line: 88 */   __int64 v86; // rcx
/* line: 89 */   __int64 v87; // r8
/* line: 90 */   __int64 v88; // rdx
/* line: 91 */   __int64 v89; // rbx
/* line: 92 */   __int64 v90; // rcx
/* line: 93 */   __int64 v91; // rax
/* line: 94 */   __int64 v92; // rdx
/* line: 95 */   __int64 v93; // rcx
/* line: 96 */   __int64 v94; // r8
/* line: 97 */   __int64 v95; // rcx
/* line: 98 */   __int64 v96; // rax
/* line: 99 */   __int64 v97; // rdx
/* line: 100 */   __int64 v98; // rcx
/* line: 101 */   __int64 v99; // r8
/* line: 102 */   __int64 v100; // rax
/* line: 103 */   __int64 v101; // rdx
/* line: 104 */   __int64 v102; // rcx
/* line: 105 */   __int64 v103; // r8
/* line: 106 */   __int64 v104; // rcx
/* line: 107 */   __int64 v105; // rax
/* line: 108 */   __int64 v106; // rdx
/* line: 109 */   __int64 v107; // rdx
/* line: 110 */   __int64 v108; // rcx
/* line: 111 */   __int64 v109; // r8
/* line: 112 */   __int64 v110; // rbx
/* line: 113 */   __int64 v111; // rcx
/* line: 114 */   __int64 v112; // rax
/* line: 115 */   __int64 v113; // rdx
/* line: 116 */   __int64 v114; // rcx
/* line: 117 */   __int64 v115; // r8
/* line: 118 */   __int64 v116; // rcx
/* line: 119 */   __int64 v117; // rax
/* line: 120 */   __int64 v118; // rdx
/* line: 121 */   __int64 v119; // rcx
/* line: 122 */   __int64 v120; // r8
/* line: 123 */   __int64 v121; // rcx
/* line: 124 */   __int64 v122; // r8
/* line: 125 */   __int64 v123; // rdx
/* line: 126 */   __int64 v124; // rax
/* line: 127 */   __int64 v125; // rcx
/* line: 128 */   bool v126; // al
/* line: 129 */   __int64 v127; // rcx
/* line: 130 */   __int64 v128; // rax
/* line: 131 */   __int64 v129; // rdx
/* line: 132 */   __int64 v130; // rax
/* line: 133 */   __int64 v131; // rcx
/* line: 134 */   __int64 v132; // rax
/* line: 135 */   __int64 v133; // rax
/* line: 136 */   __int64 v134; // rax
/* line: 137 */   __int64 v135; // rax
/* line: 138 */   __int64 v136; // rcx
/* line: 139 */   __int64 v137; // rcx
/* line: 140 */   __int64 v138; // rax
/* line: 141 */   __int64 v139; // rdx
/* line: 142 */   __int64 v140; // rcx
/* line: 143 */   __int64 v141; // r8
/* line: 144 */   __int64 v142; // rdx
/* line: 145 */   __int64 v143; // rcx
/* line: 146 */   __int64 v144; // r8
/* line: 147 */   __int64 v145; // rax
/* line: 148 */   __int64 v146; // rcx
/* line: 149 */   __int64 v147; // rax
/* line: 150 */   __int64 v148; // rax
/* line: 151 */   __int64 v149; // rbx
/* line: 152 */   __int64 v150; // rdi
/* line: 153 */   __int64 v151; // rdx
/* line: 154 */   __int64 v152; // rcx
/* line: 155 */   __int64 v153; // r8
/* line: 156 */   __int64 v154; // rdx
/* line: 157 */   __int64 v155; // rcx
/* line: 158 */   __int64 v156; // r8
/* line: 159 */   __int64 v157; // rax
/* line: 160 */   __int64 v158; // rcx
/* line: 161 */   __int64 v159; // rcx
/* line: 162 */   __int64 v160; // rcx
/* line: 163 */   __int64 v161; // rdx
/* line: 164 */   __int64 v162; // r8
/* line: 165 */   __int64 v163; // rcx
/* line: 166 */   __int64 v164; // rdx
/* line: 167 */   int v165; // r12d
/* line: 168 */   int v166; // r13d
/* line: 169 */   int v167; // r14d
/* line: 170 */   __int64 v168; // rax
/* line: 171 */   __int64 v169; // rax
/* line: 172 */   __int64 v170; // rbx
/* line: 173 */   __int64 v171; // rdi
/* line: 174 */   __int64 v172; // rdx
/* line: 175 */   __int64 v173; // rcx
/* line: 176 */   __int64 v174; // r8
/* line: 177 */   __int64 v175; // rdx
/* line: 178 */   __int64 v176; // rcx
/* line: 179 */   __int64 v177; // r8
/* line: 180 */   __int64 v178; // rax
/* line: 181 */   __int64 v179; // rcx
/* line: 182 */   __int64 v180; // rdx
/* line: 183 */   __int64 v181; // rdx
/* line: 184 */   __int64 v182; // rcx
/* line: 185 */   __int64 v183; // r8
/* line: 186 */   __int64 v184; // rdi
/* line: 187 */   __int64 v185; // rdx
/* line: 188 */   __int64 v186; // rcx
/* line: 189 */   __int64 v187; // r8
/* line: 190 */   __int64 v188; // rax
/* line: 191 */   __int64 v189; // r15
/* line: 192 */   int v190; // r14d
/* line: 193 */   __int64 v191; // rdx
/* line: 194 */   __m128i v192; // xmm8
/* line: 195 */   __int64 v193; // rdx
/* line: 196 */   __int64 v194; // rcx
/* line: 197 */   __int64 v195; // r8
/* line: 198 */   __int64 v196; // rcx
/* line: 199 */   __int64 v197; // rax
/* line: 200 */   __int64 v198; // rdx
/* line: 201 */   __int64 v199; // rcx
/* line: 202 */   __int64 v200; // r8
/* line: 203 */   __m128 v201; // xmm6
/* line: 204 */   float v202; // xmm7_4
/* line: 205 */   float v203; // xmm6_4
/* line: 206 */   _DWORD *v204; // rbx
/* line: 207 */   __int64 v205; // rdx
/* line: 208 */   __int64 v206; // rcx
/* line: 209 */   __int64 v207; // r8
/* line: 210 */   __int64 v208; // rcx
/* line: 211 */   __int64 v209; // rcx
/* line: 212 */   char v210; // r15
/* line: 213 */   __int64 v211; // rbx
/* line: 214 */   __int64 v212; // rdx
/* line: 215 */   __int64 v213; // rcx
/* line: 216 */   __int64 v214; // r8
/* line: 217 */   __int64 v215; // rax
/* line: 218 */   __int64 v216; // rax
/* line: 219 */   __int64 v217; // rax
/* line: 220 */   __int64 v218; // rdx
/* line: 221 */   __int64 v219; // rcx
/* line: 222 */   __int64 v220; // r8
/* line: 223 */   __int64 v221; // rcx
/* line: 224 */   __int64 v222; // rax
/* line: 225 */   __int64 v223; // rcx
/* line: 226 */   __int64 v224; // rdx
/* line: 227 */   __int64 v225; // rcx
/* line: 228 */   __int64 v226; // r8
/* line: 229 */   __int64 v227; // rax
/* line: 230 */   __int64 v228; // rcx
/* line: 231 */   __int64 v229; // rcx
/* line: 232 */   __int64 v230; // rdx
/* line: 233 */   __int64 v231; // rcx
/* line: 234 */   __int64 v232; // r8
/* line: 235 */   __int64 v233; // rax
/* line: 236 */   __int64 v234; // rcx
/* line: 237 */   __int64 v235; // rbx
/* line: 238 */   __int64 v236; // rdi
/* line: 239 */   __int64 v237; // rax
/* line: 240 */   __int64 v238; // rdx
/* line: 241 */   __int64 v239; // rcx
/* line: 242 */   __int64 v240; // r8
/* line: 243 */   __int64 v241; // rdx
/* line: 244 */   __int64 v242; // rcx
/* line: 245 */   __int64 v243; // r8
/* line: 246 */   __int64 v244; // rax
/* line: 247 */   __int64 v245; // rdx
/* line: 248 */   __int64 v246; // rdx
/* line: 249 */   __int64 v247; // rcx
/* line: 250 */   __int64 v248; // r8
/* line: 251 */   __int64 v250; // rax
/* line: 252 */   __int64 v251; // rcx
/* line: 253 */   __int64 v252; // rax
/* line: 254 */   __int64 v253; // rax
/* line: 255 */   __int64 v254; // rax
/* line: 256 */   __int64 v255; // rcx
/* line: 257 */   __int64 v256; // rdi
/* line: 258 */   __int64 v257; // rbx
/* line: 259 */   __int64 v258; // rax
/* line: 260 */   __int64 v259; // rdx
/* line: 261 */   __int64 v260; // rcx
/* line: 262 */   __int64 v261; // r8
/* line: 263 */   __int64 v262; // rax
/* line: 264 */   __int64 v263; // r15
/* line: 265 */   __int64 v264; // rax
/* line: 266 */   __int64 v265; // r14
/* line: 267 */   __int64 v266; // rax
/* line: 268 */   __int64 v267; // rsi
/* line: 269 */   __int64 v268; // rbx
/* line: 270 */   __int64 v269; // rdi
/* line: 271 */   __int64 v270; // rax
/* line: 272 */   __int64 v271; // rax
/* line: 273 */   __int64 v272; // rdi
/* line: 274 */   __int64 v273; // rax
/* line: 275 */   __int64 v274; // rbx
/* line: 276 */   __int64 v275; // rax
/* line: 277 */   __int64 v276; // rax
/* line: 278 */   __int64 v277; // r15
/* line: 279 */   __int64 v278; // rax
/* line: 280 */   __int64 v279; // r14
/* line: 281 */   __int64 v280; // rax
/* line: 282 */   __int64 v281; // rbx
/* line: 283 */   __int64 v282; // rdi
/* line: 284 */   __int64 v283; // rsi
/* line: 285 */   __int64 v284; // rax
/* line: 286 */   __int64 v285; // rax
/* line: 287 */   __int64 v286; // rdi
/* line: 288 */   __int64 v287; // rax
/* line: 289 */   __int64 v288; // rbx
/* line: 290 */   __int64 v289; // rax
/* line: 291 */ 
/* line: 292, address: 0x180368c5e */   a29 = a1;
/* line: 293, address: 0x180368c6d */   if ( !byte_18297C806 )
/* line: 294 */   {
/* line: 295, address: 0x180368c7a */     sub_18020DF90(&qword_1827E6A48);
/* line: 296, address: 0x180368c86 */     sub_18020DF90(&qword_1827DDF08);
/* line: 297, address: 0x180368c92 */     sub_18020DF90(&qword_1827EBFE0);
/* line: 298, address: 0x180368c9e */     sub_18020DF90(&qword_1827ECBC0);
/* line: 299, address: 0x180368caa */     sub_18020DF90(&qword_1827EB3C8);
/* line: 300, address: 0x180368cb6 */     sub_18020DF90(&qword_182806460);
/* line: 301, address: 0x180368cc2 */     sub_18020DF90(&qword_1827F2158);
/* line: 302, address: 0x180368cce */     sub_18020DF90(&qword_1827F21F8);
/* line: 303, address: 0x180368cda */     sub_18020DF90(&qword_1828064F8);
/* line: 304, address: 0x180368ce6 */     sub_18020DF90(&unk_1827F2298);
/* line: 305, address: 0x180368cf2 */     sub_18020DF90(&unk_182806590);
/* line: 306, address: 0x180368cfe */     sub_18020DF90(&qword_18280A090);
/* line: 307, address: 0x180368d0a */     sub_18020DF90(&qword_182810BB8);
/* line: 308, address: 0x180368d16 */     sub_18020DF90(&qword_1827FC8E8);
/* line: 309, address: 0x180368d22 */     sub_18020DF90(&qword_1827CC5A0);
/* line: 310, address: 0x180368d2e */     sub_18020DF90(&qword_1827FCD48);
/* line: 311, address: 0x180368d3a */     sub_18020DF90(&qword_182810B20);
/* line: 312, address: 0x180368d46 */     sub_18020DF90(&unk_182810F28);
/* line: 313, address: 0x180368d52 */     sub_18020DF90(&unk_1827EAEA0);
/* line: 314, address: 0x180368d5e */     sub_18020DF90(&unk_182813408);
/* line: 315, address: 0x180368d6a */     sub_18020DF90(&unk_1827D6BD8);
/* line: 316, address: 0x180368d76 */     sub_18020DF90(&qword_1827FCE88);
/* line: 317, address: 0x180368d82 */     sub_18020DF90(&qword_182810FB8);
/* line: 318, address: 0x180368d8e */     sub_18020DF90(&qword_1827CC280);
/* line: 319, address: 0x180368d9a */     sub_18020DF90(&qword_1827D6C78);
/* line: 320, address: 0x180368da6 */     sub_18020DF90(&qword_1827EAF40);
/* line: 321, address: 0x180368db2 */     sub_18020DF90(&qword_182825220);
/* line: 322, address: 0x180368dbe */     sub_18020DF90(&qword_1827DEC48);
/* line: 323, address: 0x180368dca */     sub_18020DF90(&qword_1827E7460);
/* line: 324, address: 0x180368dd6 */     sub_18020DF90(&qword_18280A1B0);
/* line: 325, address: 0x180368de2 */     sub_18020DF90(&qword_1827EF940);
/* line: 326, address: 0x180368dee */     sub_18020DF90(&qword_1827EF9E0);
/* line: 327, address: 0x180368dfa */     sub_18020DF90(&qword_1827E2A60);
/* line: 328, address: 0x180368e06 */     sub_18020DF90(&qword_1827EF270);
/* line: 329, address: 0x180368e12 */     sub_18020DF90(&qword_1827F43F8);
/* line: 330, address: 0x180368e1e */     sub_18020DF90(&qword_182805218);
/* line: 331, address: 0x180368e2a */     sub_18020DF90(&qword_182811CE0);
/* line: 332, address: 0x180368e2f */     byte_18297C806 = 1;
/* line: 333 */   }
/* line: 334, address: 0x180368e3b */   *(_OWORD *)&a21 = 0i64;
/* line: 335, address: 0x180368e43 */   a23 = 0i64;
/* line: 336, address: 0x180368e4e */   *(_OWORD *)&a24 = 0i64;
/* line: 337, address: 0x180368e56 */   a26 = 0i64;
/* line: 338, address: 0x180368e5e */   a7 = 0i64;
/* line: 339, address: 0x180368e63 */   a17 = 0;
/* line: 340, address: 0x180368e6c */   HIDWORD(a6) = *(_DWORD *)a1;
/* line: 341, address: 0x180368e70 */   v60 = *(_QWORD **)(a1 + 32);
/* line: 342, address: 0x180368e74 */   a12 = v60;
/* line: 343, address: 0x180368e79 */   a27 = v60;
/* line: 344, address: 0x180368e87 */   if ( HIDWORD(a6) )
/* line: 345 */   {
/* line: 346, address: 0x180368eb2 */     if ( HIDWORD(a6) != 1 )
/* line: 347 */     {
/* line: 348, address: 0x180368edd */       if ( !v60 )
/* line: 349, address: 0x180369fd5 */         sub_18020E270(a1, a2, a3);
/* line: 350, address: 0x180368ee3 */       v61 = v60[28];
/* line: 351, address: 0x180368eed */       if ( !v61 )
/* line: 352, address: 0x180369fd0 */         sub_18020E270(a1, a2, a3);
/* line: 353, address: 0x180368ef3 */       v62 = *(_DWORD *)(v61 + 24);
/* line: 354, address: 0x180368ef6 */       *(_DWORD *)(a1 + 48) = v62;
/* line: 355, address: 0x180368efb */       if ( v62 )
/* line: 356 */       {
/* line: 357, address: 0x180368f0d */         v63 = sub_18020E210(qword_1827ECBC0);
/* line: 358, address: 0x180368f15 */         sub_18038B4E0(v63, 0i64);
/* line: 359, address: 0x180368f1a */         v60[11] = v63;
/* line: 360, address: 0x180368f25 */         sub_18020D3E0(v60 + 11, v63);
/* line: 361, address: 0x180368f2a */         *(_DWORD *)(a1 + 52) = 0;
/* line: 362, address: 0x180368f2a */         goto LABEL_11;
/* line: 363 */       }
/* line: 364 */ LABEL_165:
/* line: 365, address: 0x180369b71 */       *(_DWORD *)a1 = -2;
/* line: 366, address: 0x180369b7e */       if ( !*(_DWORD *)(qword_1827EBFE0 + 224) )
/* line: 367, address: 0x180369b87 */         il2cpp_runtime_class_init(qword_1827EBFE0);
/* line: 368, address: 0x180369bc1 */       return sub_181147C60(a1 + 8, 0i64);
/* line: 369 */     }
/* line: 370, address: 0x180368eb8 */     a7 = *(_QWORD *)(a1 + 56);
/* line: 371, address: 0x180368ebf */     *(_QWORD *)(a1 + 56) = 0i64;
/* line: 372, address: 0x180368ec3 */     HIDWORD(a6) = -1;
/* line: 373, address: 0x180368ecb */     *(_DWORD *)a1 = -1;
/* line: 374, address: 0x180368ed5 */     goto LABEL_159;
/* line: 375 */   }
/* line: 376, address: 0x180368e8d */   a7 = *(_QWORD *)(a1 + 56);
/* line: 377, address: 0x180368e94 */   *(_QWORD *)(a1 + 56) = 0i64;
/* line: 378, address: 0x180368e98 */   HIDWORD(a6) = -1;
/* line: 379, address: 0x180368ea0 */   *(_DWORD *)a1 = -1;
/* line: 380 */ LABEL_143:
/* line: 381, address: 0x180369999 */   sub_181148530(&a7, 0i64);
/* line: 382, address: 0x1803699a5 */   v244 = *(_QWORD *)(a1 + 40);
/* line: 383, address: 0x1803699ac */   if ( !v244 )
/* line: 384, address: 0x180369ee5 */     sub_18020E270(v242, v241, v243);
/* line: 385, address: 0x1803699b2 */   v245 = *(_QWORD *)(v244 + 32);
/* line: 386, address: 0x1803699b9 */   if ( !v60 )
/* line: 387, address: 0x180369ee0 */     sub_18020E270(v242, v245, v243);
/* line: 388, address: 0x1803699c9 */   sub_1805732F0(v60, v245, *(_QWORD *)(v244 + 16), 0i64);
/* line: 389 */ LABEL_152:
/* line: 390, address: 0x180369a68 */   v254 = *(_QWORD *)(a1 + 40);
/* line: 391, address: 0x180369a6f */   if ( !v254 )
/* line: 392, address: 0x180369ef9 */     sub_18020E270(v247, v246, v248);
/* line: 393, address: 0x180369a75 */   v255 = *(_QWORD *)(v254 + 16);
/* line: 394, address: 0x180369a7c */   if ( !v255 )
/* line: 395, address: 0x180369ef4 */     sub_18020E270(0i64, v246, v248);
/* line: 396, address: 0x180369a86 */   if ( *(int *)(v255 + 24) <= 0 )
/* line: 397, address: 0x180369a86 */     goto LABEL_160;
/* line: 398, address: 0x180369a88 */   v256 = *(_QWORD *)(a1 + 40);
/* line: 399, address: 0x180369a97 */   v257 = sub_18020E210(qword_1827E6A48);
/* line: 400, address: 0x180369aaa */   sub_18062A300(v257, v256, qword_1827EF9E0, 0i64);
/* line: 401, address: 0x180369ab6 */   if ( !*(_DWORD *)(qword_18280A1B0 + 224) )
/* line: 402, address: 0x180369abf */     il2cpp_runtime_class_init(qword_18280A1B0);
/* line: 403, address: 0x180369ac9 */   v258 = sub_1810749C0(v257, 0i64);
/* line: 404, address: 0x180369ad1 */   if ( !v258 )
/* line: 405, address: 0x180369eef */     sub_18020E270(v260, v259, v261);
/* line: 406, address: 0x180369ae1 */   a7 = sub_18106CCC0(v258, 0i64);
/* line: 407, address: 0x180369aed */   if ( (unsigned __int8)sub_18094F690(&a7, 0i64) )
/* line: 408 */   {
/* line: 409 */ LABEL_159:
/* line: 410, address: 0x180369af6 */     sub_181148530(&a7, 0i64);
/* line: 411 */ LABEL_160:
/* line: 412, address: 0x180369b02 */     *(_QWORD *)(a1 + 40) = 0i64;
/* line: 413, address: 0x180369b10 */     sub_18020D3E0(a1 + 40, 0i64);
/* line: 414, address: 0x180369b15 */     while ( 1 )
/* line: 415 */     {
/* line: 416, address: 0x180369b15 */       ++*(_DWORD *)(a1 + 52);
/* line: 417 */ LABEL_11:
/* line: 418, address: 0x180368f3b */       if ( *(_DWORD *)(a1 + 52) >= *(_DWORD *)(a1 + 48) )
/* line: 419, address: 0x180368f3b */         goto LABEL_165;
/* line: 420, address: 0x180368f4d */       v64 = sub_18020E210(qword_1827E2A60);
/* line: 421, address: 0x180368f55 */       nullsub_4(v64, 0i64);
/* line: 422, address: 0x180368f5a */       *(_QWORD *)(a1 + 40) = v64;
/* line: 423, address: 0x180368f65 */       sub_18020D3E0(a1 + 40, v64);
/* line: 424, address: 0x180368f6a */       v67 = *(_QWORD *)(a1 + 40);
/* line: 425, address: 0x180368f71 */       if ( !v67 )
/* line: 426, address: 0x180369fcb */         sub_18020E270(0i64, v65, v66);
/* line: 427, address: 0x180368f77 */       *(_QWORD *)(v67 + 40) = v60;
/* line: 428, address: 0x180368f82 */       sub_18020D3E0(v67 + 40, v60);
/* line: 429, address: 0x180368f87 */       v71 = *(_QWORD *)(a1 + 40);
/* line: 430, address: 0x180368f8e */       if ( !v60 )
/* line: 431, address: 0x180369fc6 */         sub_18020E270(v69, v68, v70);
/* line: 432, address: 0x180368f94 */       v72 = v60[28];
/* line: 433, address: 0x180368f9e */       if ( !v72 )
/* line: 434, address: 0x180369fc1 */         sub_18020E270(0i64, v68, v70);
/* line: 435, address: 0x180368fae */       v73 = sub_180CA5080(v72, *(unsigned int *)(a1 + 52), qword_1827D6C78);
/* line: 436, address: 0x180368fb6 */       if ( !v71 )
/* line: 437, address: 0x180369fbc */         sub_18020E270(v75, v74, v76);
/* line: 438, address: 0x180368fbc */       *(_QWORD *)(v71 + 32) = v73;
/* line: 439, address: 0x180368fc7 */       sub_18020D3E0(v71 + 32, v73);
/* line: 440, address: 0x180368fcc */       v80 = *(_QWORD *)(a1 + 40);
/* line: 441, address: 0x180368fd3 */       if ( !v80 )
/* line: 442, address: 0x180369fb7 */         sub_18020E270(v78, v77, v79);
/* line: 443, address: 0x180368fd9 */       v81 = *(_QWORD *)(v80 + 32);
/* line: 444, address: 0x180368fe0 */       if ( !v81 )
/* line: 445, address: 0x180369fb2 */         sub_18020E270(0i64, v77, v79);
/* line: 446, address: 0x180368fea */       if ( *(_DWORD *)(v81 + 36) == -1 )
/* line: 447 */       {
/* line: 448, address: 0x1803690d7 */         v110 = v60[11];
/* line: 449, address: 0x1803690db */         v111 = v60[16];
/* line: 450, address: 0x1803690e5 */         if ( !v111 )
/* line: 451, address: 0x180369fad */           sub_18020E270(0i64, v77, v79);
/* line: 452, address: 0x1803690ed */         v112 = sub_18052EE90(v111, 0i64);
/* line: 453, address: 0x1803690f5 */         if ( !v112 )
/* line: 454, address: 0x180369fa8 */           sub_18020E270(v114, v113, v115);
/* line: 455, address: 0x1803690fb */         v116 = *(_QWORD *)(v112 + 64);
/* line: 456, address: 0x180369102 */         if ( !v116 )
/* line: 457, address: 0x180369fa3 */           sub_18020E270(0i64, v113, v115);
/* line: 458, address: 0x180369111 */         v117 = sub_180CA5080(v116, 0i64, qword_1827EAF40);
/* line: 459, address: 0x180369119 */         if ( !v110 )
/* line: 460, address: 0x180369f9e */           sub_18020E270(v119, v118, v120);
/* line: 461, address: 0x180369128 */         sub_18038B430(v110, v117, 0i64);
/* line: 462, address: 0x18036912d */         v123 = v60[11];
/* line: 463, address: 0x180369134 */         if ( !v123 )
/* line: 464, address: 0x180369f99 */           sub_18020E270(v121, 0i64, v122);
/* line: 465, address: 0x18036913a */         v124 = *(_QWORD *)(a1 + 40);
/* line: 466, address: 0x180369141 */         if ( !v124 )
/* line: 467, address: 0x180369f94 */           sub_18020E270(v121, v123, v122);
/* line: 468, address: 0x180369147 */         v125 = *(_QWORD *)(v124 + 32);
/* line: 469, address: 0x18036914e */         if ( !v125 )
/* line: 470, address: 0x180369f8f */           sub_18020E270(0i64, v123, v122);
/* line: 471, address: 0x180369154 */         v126 = 0;
/* line: 472, address: 0x180369156 */         if ( !*(_BYTE *)(v125 + 33) )
/* line: 473, address: 0x18036915e */           v126 = *(_BYTE *)(v125 + 34) == 0;
/* line: 474, address: 0x180369161 */         v127 = *(_QWORD *)(v123 + 32);
/* line: 475, address: 0x180369168 */         if ( !v127 )
/* line: 476, address: 0x180369f8a */           sub_18020E270(0i64, v123, v122);
/* line: 477, address: 0x18036916e */         *(_BYTE *)(v127 + 16) = v126;
/* line: 478, address: 0x180369171 */         v128 = v60[11];
/* line: 479, address: 0x180369178 */         if ( !v128 )
/* line: 480, address: 0x180369f85 */           sub_18020E270(v127, v123, v122);
/* line: 481, address: 0x18036917e */         v129 = *(_QWORD *)(v128 + 32);
/* line: 482, address: 0x180369182 */         v130 = *(_QWORD *)(a1 + 40);
/* line: 483, address: 0x180369189 */         if ( !v130 )
/* line: 484, address: 0x180369f80 */           sub_18020E270(v127, v129, v122);
/* line: 485, address: 0x18036918f */         v131 = *(_QWORD *)(v130 + 32);
/* line: 486, address: 0x180369196 */         if ( !v131 )
/* line: 487, address: 0x180369f7b */           sub_18020E270(0i64, v129, v122);
/* line: 488, address: 0x1803691a3 */         if ( !v129 )
/* line: 489, address: 0x180369f76 */           sub_18020E270(v131, 0i64, v122);
/* line: 490, address: 0x1803691a9 */         *(_BYTE *)(v129 + 17) = *(_BYTE *)(v131 + 34);
/* line: 491, address: 0x1803691ac */         v132 = *(_QWORD *)(a1 + 40);
/* line: 492, address: 0x1803691b3 */         if ( !v132 )
/* line: 493, address: 0x180369f71 */           sub_18020E270(v131, v129, v122);
/* line: 494, address: 0x1803691b9 */         v133 = *(_QWORD *)(v132 + 32);
/* line: 495, address: 0x1803691c0 */         if ( !v133 )
/* line: 496, address: 0x180369f6c */           sub_18020E270(v131, v129, v122);
/* line: 497, address: 0x1803691c6 */         if ( *(_BYTE *)(v133 + 33) )
/* line: 498 */         {
/* line: 499, address: 0x1803691d0 */           v131 = *(_QWORD *)(*(_QWORD *)(a1 + 40) + 32i64);
/* line: 500, address: 0x1803691d4 */           if ( !*(_BYTE *)(v131 + 34) )
/* line: 501 */           {
/* line: 502, address: 0x1803691da */             v134 = v60[11];
/* line: 503, address: 0x1803691e1 */             if ( !v134 )
/* line: 504, address: 0x180369c5c */               sub_18020E270(v131, v129, v122);
/* line: 505, address: 0x1803691e7 */             v131 = *(_QWORD *)(v134 + 32);
/* line: 506, address: 0x1803691ee */             if ( !v131 )
/* line: 507, address: 0x180369c57 */               sub_18020E270(0i64, v129, v122);
/* line: 508, address: 0x1803691f4 */             *(_BYTE *)(v131 + 44) = 0;
/* line: 509 */           }
/* line: 510 */         }
/* line: 511, address: 0x1803691f8 */         v135 = *(_QWORD *)(a1 + 40);
/* line: 512, address: 0x1803691ff */         if ( !v135 )
/* line: 513, address: 0x180369f67 */           sub_18020E270(v131, v129, v122);
/* line: 514, address: 0x180369205 */         v136 = *(_QWORD *)(v135 + 32);
/* line: 515, address: 0x18036920c */         if ( !v136 )
/* line: 516, address: 0x180369f62 */           sub_18020E270(0i64, v129, v122);
/* line: 517, address: 0x180369212 */         v137 = *(_QWORD *)(v136 + 40);
/* line: 518, address: 0x180369219 */         if ( !v137 )
/* line: 519, address: 0x180369f5d */           sub_18020E270(0i64, v129, v122);
/* line: 520, address: 0x180369228 */         v138 = sub_180CA5080(v137, 0i64, qword_1827FCE88);
/* line: 521, address: 0x180369230 */         if ( !v138 )
/* line: 522, address: 0x180369f58 */           sub_18020E270(v140, v139, v141);
/* line: 523, address: 0x180369244 */         if ( (unsigned __int8)sub_18116A120(*(_QWORD *)(v138 + 48), qword_1827EF270, 0i64) )
/* line: 524 */         {
/* line: 525, address: 0x18036924d */           v145 = v60[11];
/* line: 526, address: 0x180369254 */           if ( !v145 )
/* line: 527, address: 0x180369c70 */             sub_18020E270(v143, v142, v144);
/* line: 528, address: 0x18036925a */           v146 = *(_QWORD *)(v145 + 32);
/* line: 529, address: 0x180369261 */           if ( !v146 )
/* line: 530, address: 0x180369c6b */             sub_18020E270(0i64, v142, v144);
/* line: 531, address: 0x180369267 */           *(_DWORD *)(v146 + 20) = 1;
/* line: 532, address: 0x18036926e */           v147 = v60[11];
/* line: 533, address: 0x180369275 */           if ( !v147 )
/* line: 534, address: 0x180369c66 */             sub_18020E270(v146, v142, v144);
/* line: 535, address: 0x18036927b */           v148 = *(_QWORD *)(v147 + 32);
/* line: 536, address: 0x180369282 */           if ( !v148 )
/* line: 537, address: 0x180369c61 */             sub_18020E270(v146, v142, v144);
/* line: 538, address: 0x180369288 */           *(_BYTE *)(v148 + 47) = 0;
/* line: 539 */         }
/* line: 540 */       }
/* line: 541 */       else
/* line: 542 */       {
/* line: 543, address: 0x180368ff0 */         v82 = *(_DWORD *)(v81 + 36);
/* line: 544, address: 0x180368ff3 */         v83 = v60[16];
/* line: 545, address: 0x180368ffd */         if ( !v83 )
/* line: 546, address: 0x180369c52 */           sub_18020E270(0i64, v77, v79);
/* line: 547, address: 0x180369005 */         v84 = sub_18052EE90(v83, 0i64);
/* line: 548, address: 0x18036900d */         if ( !v84 )
/* line: 549, address: 0x180369c4d */           sub_18020E270(v86, v85, v87);
/* line: 550, address: 0x180369013 */         v88 = *(_QWORD *)(v84 + 64);
/* line: 551, address: 0x18036901a */         if ( !v88 )
/* line: 552, address: 0x180369c48 */           sub_18020E270(v86, 0i64, v87);
/* line: 553, address: 0x180369028 */         v89 = a27[11];
/* line: 554, address: 0x18036902c */         v90 = a27[16];
/* line: 555, address: 0x180369036 */         if ( v82 < *(_DWORD *)(v88 + 24) )
/* line: 556 */         {
/* line: 557, address: 0x18036907d */           if ( !v90 )
/* line: 558, address: 0x180369c43 */             sub_18020E270(0i64, v88, v87);
/* line: 559, address: 0x180369085 */           v100 = sub_18052EE90(v90, 0i64);
/* line: 560, address: 0x18036908d */           if ( !v100 )
/* line: 561, address: 0x180369c3e */             sub_18020E270(v102, v101, v103);
/* line: 562, address: 0x180369093 */           v104 = *(_QWORD *)(v100 + 64);
/* line: 563, address: 0x180369097 */           v105 = *(_QWORD *)(a1 + 40);
/* line: 564, address: 0x18036909e */           if ( !v105 )
/* line: 565, address: 0x180369c39 */             sub_18020E270(v104, v101, v103);
/* line: 566, address: 0x1803690a4 */           v106 = *(_QWORD *)(v105 + 32);
/* line: 567, address: 0x1803690ab */           if ( !v106 )
/* line: 568, address: 0x180369c34 */             sub_18020E270(v104, 0i64, v103);
/* line: 569, address: 0x1803690b4 */           if ( !v104 )
/* line: 570, address: 0x180369c2f */             sub_18020E270(0i64, v106, v103);
/* line: 571, address: 0x1803690c4 */           v96 = sub_180CA5080(v104, *(unsigned int *)(v106 + 36), qword_1827EAF40);
/* line: 572, address: 0x1803690cc */           if ( !v89 )
/* line: 573, address: 0x180369c2a */             sub_18020E270(v108, v107, v109);
/* line: 574 */         }
/* line: 575 */         else
/* line: 576 */         {
/* line: 577, address: 0x18036903b */           if ( !v90 )
/* line: 578, address: 0x180369c25 */             sub_18020E270(0i64, v88, v87);
/* line: 579, address: 0x180369043 */           v91 = sub_18052EE90(v90, 0i64);
/* line: 580, address: 0x18036904b */           if ( !v91 )
/* line: 581, address: 0x180369c20 */             sub_18020E270(v93, v92, v94);
/* line: 582, address: 0x180369051 */           v95 = *(_QWORD *)(v91 + 64);
/* line: 583, address: 0x180369058 */           if ( !v95 )
/* line: 584, address: 0x180369c1b */             sub_18020E270(0i64, v92, v94);
/* line: 585, address: 0x180369067 */           v96 = sub_180CA5080(v95, 0i64, qword_1827EAF40);
/* line: 586, address: 0x18036906f */           if ( !v89 )
/* line: 587, address: 0x180369c15 */             sub_18020E270(v98, v97, v99);
/* line: 588 */         }
/* line: 589, address: 0x180369297 */         sub_18038B430(v89, v96, 0i64);
/* line: 590 */       }
/* line: 591, address: 0x18036929c */       v149 = *(_QWORD *)(a1 + 40);
/* line: 592, address: 0x1803692ac */       v150 = sub_18020E210(qword_182825220);
/* line: 593, address: 0x1803692b9 */       sub_180B7C7A0(v150, qword_182810B20);
/* line: 594, address: 0x1803692c1 */       if ( !v149 )
/* line: 595, address: 0x180369f53 */         sub_18020E270(v152, v151, v153);
/* line: 596, address: 0x1803692c7 */       *(_QWORD *)(v149 + 24) = v150;
/* line: 597, address: 0x1803692d2 */       sub_18020D3E0(v149 + 24, v150);
/* line: 598, address: 0x1803692d7 */       v157 = v60[11];
/* line: 599, address: 0x1803692de */       if ( !v157 )
/* line: 600, address: 0x180369f4e */         sub_18020E270(v155, v154, v156);
/* line: 601, address: 0x1803692e4 */       v158 = *(_QWORD *)(v157 + 32);
/* line: 602, address: 0x1803692eb */       if ( !v158 )
/* line: 603, address: 0x180369f49 */         sub_18020E270(0i64, v154, v156);
/* line: 604, address: 0x1803692f1 */       if ( *(_BYTE *)(v158 + 24) )
/* line: 605 */       {
/* line: 606, address: 0x180369302 */         v159 = v60[15];
/* line: 607, address: 0x180369309 */         if ( !v159 )
/* line: 608, address: 0x180369f44 */           sub_18020E270(0i64, v154, v156);
/* line: 609, address: 0x180369322 */         a58 = sub_1811722E0(*(_QWORD *)(v159 + 88), qword_182811CE0, 0i64);
/* line: 610 */       }
/* line: 611 */       else
/* line: 612 */       {
/* line: 613, address: 0x1803692f9 */         a58 = 0;
/* line: 614 */       }
/* line: 615, address: 0x18036932d */       v160 = v60[15];
/* line: 616, address: 0x180369334 */       if ( !v160 )
/* line: 617, address: 0x180369f3f */         sub_18020E270(0i64, v154, v156);
/* line: 618, address: 0x18036934d */       a59 = sub_18116A120(*(_QWORD *)(v160 + 88), qword_1827F43F8, 0i64);
/* line: 619, address: 0x180369358 */       v163 = v60[11];
/* line: 620, address: 0x18036935f */       if ( !v163 )
/* line: 621, address: 0x180369f3a */         sub_18020E270(0i64, v161, v162);
/* line: 622, address: 0x180369365 */       v164 = *(_QWORD *)(v163 + 32);
/* line: 623, address: 0x18036936c */       if ( !v164 )
/* line: 624, address: 0x180369f35 */         sub_18020E270(v163, 0i64, v162);
/* line: 625, address: 0x180369372 */       v165 = *(_DWORD *)(v164 + 36);
/* line: 626, address: 0x180369376 */       HIDWORD(a9) = v165;
/* line: 627, address: 0x18036937b */       v166 = *(_DWORD *)(v164 + 40);
/* line: 628, address: 0x18036937f */       LODWORD(a10) = v166;
/* line: 629, address: 0x180369384 */       v167 = 0;
/* line: 630, address: 0x180369387 */       LODWORD(a8) = 0;
/* line: 631, address: 0x18036938c */       v168 = *(_QWORD *)(a1 + 40);
/* line: 632, address: 0x180369393 */       if ( !v168 )
/* line: 633, address: 0x180369f30 */         sub_18020E270(v163, v164, v162);
/* line: 634, address: 0x180369399 */       v169 = *(_QWORD *)(v168 + 32);
/* line: 635, address: 0x1803693a0 */       if ( !v169 )
/* line: 636, address: 0x180369f2b */         sub_18020E270(v163, v164, v162);
/* line: 637, address: 0x1803693a6 */       v170 = *(_QWORD *)(v169 + 40);
/* line: 638, address: 0x1803693b6 */       v171 = sub_18020E210(qword_1827EB3C8);
/* line: 639, address: 0x1803693c9 */       sub_18093A5A0(v171, v60, qword_1827E7460, 0i64);
/* line: 640, address: 0x1803693d1 */       if ( !v170 )
/* line: 641, address: 0x180369f26 */         sub_18020E270(v173, v172, v174);
/* line: 642, address: 0x1803693e4 */       sub_180CF5940(v170, v171, qword_1827FCD48);
/* line: 643, address: 0x1803693e9 */       v178 = *(_QWORD *)(a1 + 40);
/* line: 644, address: 0x1803693f0 */       if ( !v178 )
/* line: 645, address: 0x180369f21 */         sub_18020E270(v176, v175, v177);
/* line: 646, address: 0x1803693f6 */       v179 = *(_QWORD *)(v178 + 32);
/* line: 647, address: 0x1803693fd */       if ( !v179 )
/* line: 648, address: 0x180369f1c */         sub_18020E270(0i64, v175, v177);
/* line: 649, address: 0x180369403 */       v180 = *(_QWORD *)(v179 + 40);
/* line: 650, address: 0x18036940a */       if ( !v180 )
/* line: 651, address: 0x180369f17 */         sub_18020E270(v179, 0i64, v177);
/* line: 652, address: 0x18036941c */       sub_180C97960(&a13, v180, qword_1827FC8E8);
/* line: 653, address: 0x180369426 */       *(_OWORD *)&a21 = *(_OWORD *)&a13;
/* line: 654, address: 0x180369434 */       a23 = a15;
/* line: 655, address: 0x180369442 */       a31 = (char *)&a6 + 4;
/* line: 656, address: 0x180369452 */       a32 = &a21;
/* line: 657, address: 0x18036945a */       a18 = 0i64;
/* line: 658, address: 0x18036946a */       *(_OWORD *)&a19 = *(_OWORD *)&a31;
/* line: 659, address: 0x180369496 */       while ( (unsigned __int8)sub_180A70C90(&a21, qword_1827F21F8) )
/* line: 660 */       {
/* line: 661, address: 0x18036949c */         v184 = a23;
/* line: 662, address: 0x1803694a4 */         a28 = a23;
/* line: 663, address: 0x1803694af */         if ( !a23 )
/* line: 664, address: 0x180369ed5 */           sub_18020E270(v182, v181, v183);
/* line: 665, address: 0x1803694c3 */         if ( (unsigned __int8)sub_18116A120(*(_QWORD *)(a23 + 48), qword_1827EF270, 0i64) )
/* line: 666 */         {
/* line: 667, address: 0x1803694d3 */           if ( !v184 )
/* line: 668, address: 0x180369da1 */             sub_18020E270(v186, v185, v187);
/* line: 669, address: 0x1803694d9 */           v188 = *(_QWORD *)(v184 + 200);
/* line: 670, address: 0x1803694e3 */           if ( !v188 )
/* line: 671, address: 0x180369d9c */             sub_18020E270(v186, v185, v187);
/* line: 672, address: 0x1803694e9 */           v189 = *(_QWORD *)(v188 + 104);
/* line: 673, address: 0x1803694f0 */           if ( v189 )
/* line: 674 */           {
/* line: 675, address: 0x1803694f6 */             v190 = 0;
/* line: 676, address: 0x1803694f9 */             v191 = *(_QWORD *)(v189 + 64);
/* line: 677, address: 0x180369500 */             if ( !v191 )
/* line: 678, address: 0x180369d97 */               sub_18020E270(v186, 0i64, v187);
/* line: 679, address: 0x180369512 */             sub_180C97960(&a13, v191, qword_1827CC5A0);
/* line: 680, address: 0x18036951c */             *(_OWORD *)&a24 = *(_OWORD *)&a13;
/* line: 681, address: 0x18036952a */             a26 = a15;
/* line: 682, address: 0x180369538 */             a33 = (char *)&a6 + 4;
/* line: 683, address: 0x180369548 */             a34 = &a24;
/* line: 684, address: 0x180369550 */             a13 = 0i64;
/* line: 685, address: 0x180369555 */             v192 = *(__m128i *)&a33;
/* line: 686, address: 0x18036955e */             *(_OWORD *)&a14 = *(_OWORD *)&a33;
/* line: 687, address: 0x180369570 */             while ( 1 )
/* line: 688 */             {
/* line: 689, address: 0x180369586 */               if ( !(unsigned __int8)sub_180A70C90(&a24, qword_1828064F8) )
/* line: 690 */               {
/* line: 691, address: 0x18036968a */                 if ( *(int *)v192.m128i_i64[0] < 0 )
/* line: 692, address: 0x18036969e */                   nullsub_4(_mm_srli_si128(v192, 8).m128i_u64[0], qword_182806460);
/* line: 693, address: 0x1803696a3 */                 v167 = a8;
/* line: 694, address: 0x1803696a3 */                 break;
/* line: 695 */               }
/* line: 696, address: 0x180369597 */               if ( !a26 )
/* line: 697, address: 0x180369d8c */                 sub_18020E270(v194, v193, v195);
/* line: 698, address: 0x1803695a1 */               if ( *(_DWORD *)(a26 + 24) != -1 )
/* line: 699 */               {
/* line: 700, address: 0x1803695a7 */                 v196 = *(_QWORD *)(v189 + 56);
/* line: 701, address: 0x1803695ae */                 if ( !v196 )
/* line: 702, address: 0x180369d87 */                   sub_18020E270(0i64, v193, v195);
/* line: 703, address: 0x1803695be */                 v197 = sub_180CA5080(v196, *(unsigned int *)(a26 + 24), qword_1827CC280);
/* line: 704, address: 0x1803695c6 */                 if ( !v197 )
/* line: 705, address: 0x180369d82 */                   sub_18020E270(v199, v198, v200);
/* line: 706, address: 0x1803695cc */                 v201 = *(__m128 *)(v197 + 16);
/* line: 707, address: 0x1803695d0 */                 *(__m128 *)&a38 = v201;
/* line: 708, address: 0x1803695db */                 v202 = _mm_shuffle_ps(v201, v201, 170).m128_f32[0];
/* line: 709, address: 0x1803695e5 */                 if ( v202 == 0.0 )
/* line: 710 */                 {
/* line: 711, address: 0x1803695e7 */                   v203 = _mm_shuffle_ps(v201, v201, 255).m128_f32[0];
/* line: 712, address: 0x1803695f1 */                   if ( v203 == 0.0 )
/* line: 713, address: 0x1803695f1 */                     continue;
/* line: 714 */                 }
/* line: 715 */                 else
/* line: 716 */                 {
/* line: 717, address: 0x1803695f9 */                   v203 = *((float *)&a39 + 1);
/* line: 718 */                 }
/* line: 719, address: 0x18036960e */                 v204 = (_DWORD *)sub_18020E210(qword_1827DEC48);
/* line: 720, address: 0x180369616 */                 sub_1803AC170(v204, 0i64);
/* line: 721, address: 0x18036961e */                 if ( !v204 )
/* line: 722, address: 0x180369d7d */                   sub_18020E270(v206, v205, v207);
/* line: 723, address: 0x180369628 */                 v204[9] = a8;
/* line: 724, address: 0x18036962b */                 v204[10] = v190;
/* line: 725, address: 0x180369633 */                 v204[6] = (int)v202;
/* line: 726, address: 0x18036963a */                 v204[7] = (int)v203;
/* line: 727, address: 0x18036963d */                 v208 = *(_QWORD *)(a1 + 40);
/* line: 728, address: 0x180369644 */                 if ( !v208 )
/* line: 729, address: 0x180369d78 */                   sub_18020E270(0i64, v205, v207);
/* line: 730, address: 0x18036964a */                 v209 = *(_QWORD *)(v208 + 24);
/* line: 731, address: 0x180369651 */                 if ( !v209 )
/* line: 732, address: 0x180369d73 */                   sub_18020E270(0i64, v205, v207);
/* line: 733, address: 0x180369661 */                 sub_180002F30(v209, v204, qword_182810BB8);
/* line: 734, address: 0x180369674 */                 if ( v204[6] > v165 || v204[7] > v166 )
/* line: 735 */                 {
/* line: 736, address: 0x180369c7d */                   v262 = sub_18020DF90(&qword_1827E9420);
/* line: 737, address: 0x180369c85 */                   sub_180003010(v262);
/* line: 738, address: 0x180369c96 */                   v263 = sub_18045ACB0(122i64, 0i64);
/* line: 739, address: 0x180369c99 */                   HIDWORD(a8) = v165;
/* line: 740, address: 0x180369ca5 */                   v264 = sub_18020DF90(&qword_1827C8460);
/* line: 741, address: 0x180369cb7 */                   v265 = il2cpp_value_box(v264, (char *)&a8 + 4);
/* line: 742, address: 0x180369cba */                   LODWORD(a9) = v166;
/* line: 743, address: 0x180369cc6 */                   v266 = sub_18020DF90(&qword_1827C8460);
/* line: 744, address: 0x180369cd8 */                   v267 = il2cpp_value_box(v266, &a9);
/* line: 745, address: 0x180369cde */                   sub_180002FA0(v184);
/* line: 746, address: 0x180369ced */                   v268 = sub_180325C10(v184, 0i64);
/* line: 747, address: 0x180369cfc */                   v269 = sub_18020DF90(&qword_1827DAB38);
/* line: 748, address: 0x180369d06 */                   v270 = sub_18020DF90(&qword_1827DAB38);
/* line: 749, address: 0x180369d17 */                   v271 = sub_181167ED0(v270, v268, v269, 0i64);
/* line: 750, address: 0x180369d34 */                   v272 = sub_18116B010(v263, v265, v267, v271);
/* line: 751, address: 0x180369d3e */                   v273 = sub_18020DF90(&qword_182816D18);
/* line: 752, address: 0x180369d4b */                   v274 = sub_18020E210(v273);
/* line: 753, address: 0x180369d57 */                   sub_1803B3690(v274, v272, 0i64);
/* line: 754, address: 0x180369d63 */                   v275 = sub_18020DF90(&unk_1827EFB20);
/* line: 755, address: 0x180369d6e */                   sub_18020E230(v274, v275);
/* line: 756 */                 }
/* line: 757 */               }
/* line: 758, address: 0x18036967a */               ++v190;
/* line: 759 */             }
/* line: 760 */           }
/* line: 761 */         }
/* line: 762 */         else
/* line: 763 */         {
/* line: 764, address: 0x180369720 */           if ( !v184 )
/* line: 765, address: 0x180369ed0 */             sub_18020E270(v186, v185, v187);
/* line: 766, address: 0x180369726 */           v210 = a58;
/* line: 767, address: 0x18036974d */           if ( (int)sub_180532DF0(v184, 0i64) > 0 && (int)sub_180532870(v184, 0i64) > 0 )
/* line: 768 */           {
/* line: 769, address: 0x18036975f */             v211 = sub_18020E210(qword_1827DEC48);
/* line: 770, address: 0x180369767 */             sub_1803AC170(v211, 0i64);
/* line: 771, address: 0x18036976f */             if ( !v211 )
/* line: 772, address: 0x180369ecb */               sub_18020E270(v213, v212, v214);
/* line: 773, address: 0x180369775 */             *(_DWORD *)(v211 + 36) = v167;
/* line: 774, address: 0x180369779 */             v215 = *(_QWORD *)(v184 + 200);
/* line: 775, address: 0x180369783 */             if ( !v215 )
/* line: 776, address: 0x180369ec6 */               sub_18020E270(v213, v212, v214);
/* line: 777, address: 0x18036978e */             *(_DWORD *)(v211 + 24) = (int)*(float *)(v215 + 84);
/* line: 778, address: 0x180369791 */             v216 = *(_QWORD *)(v184 + 200);
/* line: 779, address: 0x18036979b */             if ( !v216 )
/* line: 780, address: 0x180369ec1 */               sub_18020E270(v213, v212, v214);
/* line: 781, address: 0x1803697a6 */             *(_DWORD *)(v211 + 28) = (int)*(float *)(v216 + 88);
/* line: 782, address: 0x1803697b3 */             v217 = sub_180751CD0(v184, qword_18280A090);
/* line: 783, address: 0x1803697bb */             if ( !v217 )
/* line: 784, address: 0x180369ebc */               sub_18020E270(v219, v218, v220);
/* line: 785, address: 0x1803697c1 */             v221 = *(unsigned __int8 *)(v217 + 112);
/* line: 786, address: 0x1803697c5 */             *(_BYTE *)(v211 + 52) = v221;
/* line: 787, address: 0x1803697cb */             if ( v210 )
/* line: 788 */             {
/* line: 789, address: 0x1803697cd */               v221 = *(_QWORD *)(v184 + 200);
/* line: 790, address: 0x1803697d7 */               if ( !v221 )
/* line: 791, address: 0x180369ea3 */                 sub_18020E270(0i64, v218, v220);
/* line: 792, address: 0x1803697dd */               if ( *(_BYTE *)(v221 + 72) )
/* line: 793, address: 0x1803697dd */                 goto LABEL_123;
/* line: 794 */             }
/* line: 795, address: 0x1803697fb */             if ( a59 && (unsigned __int8)sub_18116A120(*(_QWORD *)(v217 + 72), qword_182805218, 0i64) )
/* line: 796 */ LABEL_123:
/* line: 797, address: 0x180369804 */               *(_BYTE *)(v211 + 53) = 1;
/* line: 798, address: 0x180369808 */             v222 = *(_QWORD *)(a1 + 40);
/* line: 799, address: 0x18036980f */             if ( !v222 )
/* line: 800, address: 0x180369eb7 */               sub_18020E270(v221, v218, v220);
/* line: 801, address: 0x180369815 */             v223 = *(_QWORD *)(v222 + 24);
/* line: 802, address: 0x18036981c */             if ( !v223 )
/* line: 803, address: 0x180369eb2 */               sub_18020E270(0i64, v218, v220);
/* line: 804, address: 0x18036982c */             sub_180002F30(v223, v211, qword_182810BB8);
/* line: 805, address: 0x180369831 */             v227 = *(_QWORD *)(a1 + 40);
/* line: 806, address: 0x180369838 */             if ( !v227 )
/* line: 807, address: 0x180369ead */               sub_18020E270(v225, v224, v226);
/* line: 808, address: 0x18036983e */             v228 = *(_QWORD *)(v227 + 32);
/* line: 809, address: 0x180369845 */             if ( !v228 )
/* line: 810, address: 0x180369ea8 */               sub_18020E270(0i64, v224, v226);
/* line: 811, address: 0x180369863 */             if ( *(_DWORD *)(v228 + 16) != -1 && (*(_DWORD *)(v211 + 24) > v165 || *(_DWORD *)(v211 + 28) > v166) )
/* line: 812 */             {
/* line: 813, address: 0x180369dad */               v276 = sub_18020DF90(&qword_1827E9420);
/* line: 814, address: 0x180369db5 */               sub_180003010(v276);
/* line: 815, address: 0x180369dc6 */               v277 = sub_18045ACB0(122i64, 0i64);
/* line: 816, address: 0x180369dc9 */               HIDWORD(a10) = v165;
/* line: 817, address: 0x180369dd5 */               v278 = sub_18020DF90(&qword_1827C8460);
/* line: 818, address: 0x180369de7 */               v279 = il2cpp_value_box(v278, (char *)&a10 + 4);
/* line: 819, address: 0x180369dea */               a11 = v166;
/* line: 820, address: 0x180369df6 */               v280 = sub_18020DF90(&qword_1827C8460);
/* line: 821, address: 0x180369e08 */               v281 = il2cpp_value_box(v280, &a11);
/* line: 822, address: 0x180369e0e */               sub_180002FA0(v184);
/* line: 823, address: 0x180369e1d */               v282 = sub_180325C10(v184, 0i64);
/* line: 824, address: 0x180369e2c */               v283 = sub_18020DF90(&qword_1827DAB38);
/* line: 825, address: 0x180369e36 */               v284 = sub_18020DF90(&qword_1827DAB38);
/* line: 826, address: 0x180369e47 */               v285 = sub_181167ED0(v284, v282, v283, 0i64);
/* line: 827, address: 0x180369e64 */               v286 = sub_18116B010(v277, v279, v281, v285);
/* line: 828, address: 0x180369e6e */               v287 = sub_18020DF90(&qword_182816D18);
/* line: 829, address: 0x180369e7b */               v288 = sub_18020E210(v287);
/* line: 830, address: 0x180369e87 */               sub_1803B3690(v288, v286, 0i64);
/* line: 831, address: 0x180369e93 */               v289 = sub_18020DF90(&unk_1827EFB20);
/* line: 832, address: 0x180369e9e */               sub_18020E230(v288, v289);
/* line: 833 */             }
/* line: 834 */           }
/* line: 835 */         }
/* line: 836, address: 0x1803696ab */         LODWORD(a8) = ++v167;
/* line: 837 */       }
/* line: 838, address: 0x180369879 */       if ( *a19 < 0 )
/* line: 839, address: 0x18036988a */         nullsub_4(a20, qword_1827F2158);
/* line: 840, address: 0x1803698cf */       v60 = a12;
/* line: 841, address: 0x1803698d4 */       v229 = *(_QWORD *)(a1 + 40);
/* line: 842, address: 0x1803698db */       if ( !v229 )
/* line: 843, address: 0x180369f12 */         sub_18020E270(0i64, v181, v183);
/* line: 844, address: 0x1803698e1 */       *(_QWORD *)(v229 + 16) = 0i64;
/* line: 845, address: 0x1803698ef */       sub_18020D3E0(v229 + 16, 0i64);
/* line: 846, address: 0x1803698f4 */       v233 = *(_QWORD *)(a1 + 40);
/* line: 847, address: 0x1803698fb */       if ( !v233 )
/* line: 848, address: 0x180369f0d */         sub_18020E270(v231, v230, v232);
/* line: 849, address: 0x180369901 */       v234 = *(_QWORD *)(v233 + 24);
/* line: 850, address: 0x180369908 */       if ( !v234 )
/* line: 851, address: 0x180369f08 */         sub_18020E270(0i64, v230, v232);
/* line: 852, address: 0x18036990e */       if ( *(_DWORD *)(v234 + 24) )
/* line: 853 */       {
/* line: 854, address: 0x180369920 */         v235 = *(_QWORD *)(a29 + 40);
/* line: 855, address: 0x180369928 */         if ( *(_DWORD *)(v234 + 24) == 1 )
/* line: 856 */         {
/* line: 857, address: 0x180369a22 */           v250 = *(_QWORD *)(a1 + 40);
/* line: 858, address: 0x180369a29 */           if ( !v250 )
/* line: 859, address: 0x180369f03 */             sub_18020E270(v234, v230, v232);
/* line: 860, address: 0x180369a2f */           v251 = *(_QWORD *)(v250 + 24);
/* line: 861, address: 0x180369a36 */           if ( !v251 )
/* line: 862, address: 0x180369efe */             sub_18020E270(0i64, v230, v232);
/* line: 863, address: 0x180369a45 */           v252 = sub_180CA5080(v251, 0i64, qword_182810FB8);
/* line: 864, address: 0x180369a53 */           v253 = sub_18056F2A0((__int64)v60, v252, 0i64);
/* line: 865, address: 0x180369a58 */           *(_QWORD *)(v235 + 16) = v253;
/* line: 866, address: 0x180369a63 */           sub_18020D3E0(v235 + 16, v253);
/* line: 867, address: 0x180369a63 */           goto LABEL_152;
/* line: 868 */         }
/* line: 869, address: 0x18036993a */         v236 = sub_18020E210(qword_1827E6A48);
/* line: 870, address: 0x18036994d */         sub_18062A300(v236, v235, qword_1827EF940, 0i64);
/* line: 871, address: 0x180369959 */         if ( !*(_DWORD *)(qword_18280A1B0 + 224) )
/* line: 872, address: 0x180369962 */           il2cpp_runtime_class_init(qword_18280A1B0);
/* line: 873, address: 0x18036996c */         v237 = sub_1810749C0(v236, 0i64);
/* line: 874, address: 0x180369974 */         if ( !v237 )
/* line: 875, address: 0x180369eea */           sub_18020E270(v239, v238, v240);
/* line: 876, address: 0x180369984 */         a7 = sub_18106CCC0(v237, 0i64);
/* line: 877, address: 0x180369997 */         if ( !(unsigned __int8)sub_18094F690(&a7, 0i64) )
/* line: 878 */         {
/* line: 879, address: 0x1803699d5 */           HIDWORD(a6) = 0;
/* line: 880, address: 0x1803699d9 */           *(_DWORD *)a1 = 0;
/* line: 881, address: 0x1803699e0 */           *(_QWORD *)(a1 + 56) = a7;
/* line: 882, address: 0x1803699ea */           sub_18020D3E0(a1 + 56, 0i64);
/* line: 883, address: 0x1803699f6 */           if ( !*(_DWORD *)(qword_1827EBFE0 + 224) )
/* line: 884, address: 0x1803699ff */             il2cpp_runtime_class_init(qword_1827EBFE0);
/* line: 885, address: 0x1803699ff */           return sub_180722EC0(a1 + 8, &a7, a1, qword_1827DDF08);
/* line: 886 */         }
/* line: 887, address: 0x180369997 */         goto LABEL_143;
/* line: 888 */       }
/* line: 889 */     }
/* line: 890 */   }
/* line: 891, address: 0x180369b1d */   HIDWORD(a6) = 1;
/* line: 892, address: 0x180369b25 */   *(_DWORD *)a1 = 1;
/* line: 893, address: 0x180369b30 */   *(_QWORD *)(a1 + 56) = a7;
/* line: 894, address: 0x180369b3a */   sub_18020D3E0(a1 + 56, 0i64);
/* line: 895, address: 0x180369b46 */   if ( !*(_DWORD *)(qword_1827EBFE0 + 224) )
/* line: 896, address: 0x180369b4f */     il2cpp_runtime_class_init(qword_1827EBFE0);
/* line: 897, address: 0x180369b97 */   return sub_180722EC0(a1 + 8, &a7, a1, qword_1827DDF08);
/* line: 898 */ }