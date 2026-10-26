/* line: 0, address: 0x1803a8020 */ __int64 __fastcall sub_1803A8020(__int64 a1, __int64 a2, __int64 a3)
/* line: 1 */ {
/* line: 2 */   __int64 v3; // rdi
/* line: 3 */   __int64 v4; // r13
/* line: 4 */   __int64 v5; // rax
/* line: 5 */   __int64 v6; // rax
/* line: 6 */   __int64 v7; // r8
/* line: 7 */   __int64 v8; // rbx
/* line: 8 */   __int64 v9; // rsi
/* line: 9 */   int v10; // esi
/* line: 10 */   char v11; // r14
/* line: 11 */   __int64 v12; // rcx
/* line: 12 */   __int64 v13; // r8
/* line: 13 */   __int64 v14; // rdx
/* line: 14 */   __int64 v15; // rax
/* line: 15 */   __int64 v16; // rax
/* line: 16 */   int v17; // eax
/* line: 17 */   __int64 v18; // r15
/* line: 18 */   __int64 result; // rax
/* line: 19 */   __int64 v20; // rdi
/* line: 20 */   __int64 v21; // rax
/* line: 21 */   __int64 v22; // rcx
/* line: 22 */   int v23; // ebx
/* line: 23 */   int i; // eax
/* line: 24 */   int j; // eax
/* line: 25 */   __int64 v26; // rax
/* line: 26 */   unsigned int v27; // ebx
/* line: 27 */   unsigned int v28; // r14d
/* line: 28 */   int v29; // eax
/* line: 29 */   __int64 v30; // rbx
/* line: 30 */   __int64 v31; // rdx
/* line: 31 */   __int64 v32; // rcx
/* line: 32 */   __int64 v33; // r8
/* line: 33 */   __int64 v34; // r14
/* line: 34 */   __int64 v35; // rdx
/* line: 35 */   __int64 v36; // rdx
/* line: 36 */   __int64 v37; // rcx
/* line: 37 */   __int64 v38; // r8
/* line: 38 */   __int64 v39; // rdi
/* line: 39 */   __int64 v40; // rax
/* line: 40 */   __int64 v41; // rax
/* line: 41 */   int v42; // eax
/* line: 42 */   __int64 v43; // rax
/* line: 43 */   int v44; // r15d
/* line: 44 */   int v45; // r15d
/* line: 45 */   __int64 v46; // rdx
/* line: 46 */   __int64 v47; // rcx
/* line: 47 */   __int64 v48; // r8
/* line: 48 */   __int64 v49; // rdx
/* line: 49 */   __int64 v50; // rdx
/* line: 50 */   __int64 v51; // r8
/* line: 51 */   __int64 v52; // rcx
/* line: 52 */   __int64 v53; // rax
/* line: 53 */   __int64 v54; // rax
/* line: 54 */   int v55; // eax
/* line: 55 */   __int64 v56; // rax
/* line: 56 */   char v57; // [rsp+20h] [rbp-108h]
/* line: 57 */   __int128 v58; // [rsp+38h] [rbp-F0h] BYREF
/* line: 58 */   __int64 v59; // [rsp+48h] [rbp-E0h]
/* line: 59 */   __int128 v60; // [rsp+50h] [rbp-D8h] BYREF
/* line: 60 */   __int64 v61; // [rsp+60h] [rbp-C8h]
/* line: 61 */   __int64 v62; // [rsp+68h] [rbp-C0h]
/* line: 62 */   __int64 v63; // [rsp+70h] [rbp-B8h]
/* line: 63 */   __int64 v64; // [rsp+78h] [rbp-B0h]
/* line: 64 */   __int128 *v65; // [rsp+80h] [rbp-A8h]
/* line: 65 */   __int128 v66; // [rsp+88h] [rbp-A0h] BYREF
/* line: 66 */   __int64 v67; // [rsp+98h] [rbp-90h]
/* line: 67 */   __int64 v68; // [rsp+A0h] [rbp-88h]
/* line: 68 */   __int128 v69; // [rsp+A8h] [rbp-80h] BYREF
/* line: 69 */   __int64 v70; // [rsp+B8h] [rbp-70h]
/* line: 70 */ 
/* line: 71, address: 0x1803a8044 */   v3 = a2;
/* line: 72, address: 0x1803a8047 */   v4 = a1;
/* line: 73, address: 0x1803a804a */   v62 = a1;
/* line: 74, address: 0x1803a8056 */   if ( !byte_18297CCD7 )
/* line: 75 */   {
/* line: 76, address: 0x1803a8063 */     sub_18020DF90(&qword_1827EBA08);
/* line: 77, address: 0x1803a806f */     sub_18020DF90(&qword_1827EB8C8);
/* line: 78, address: 0x1803a807b */     sub_18020DF90(&qword_1827FA298);
/* line: 79, address: 0x1803a8087 */     sub_18020DF90(&qword_1827F9938);
/* line: 80, address: 0x1803a8093 */     sub_18020DF90(&qword_1827FA338);
/* line: 81, address: 0x1803a809f */     sub_18020DF90(&qword_1827F99D8);
/* line: 82, address: 0x1803a80ab */     sub_18020DF90(&unk_1827F9A78);
/* line: 83, address: 0x1803a80b7 */     sub_18020DF90(&unk_1827FA3D8);
/* line: 84, address: 0x1803a80c3 */     sub_18020DF90(&qword_182813248);
/* line: 85, address: 0x1803a80cf */     sub_18020DF90(&qword_1828132E0);
/* line: 86, address: 0x1803a80db */     sub_18020DF90(&qword_182810CE0);
/* line: 87, address: 0x1803a80e7 */     sub_18020DF90(&qword_182810E98);
/* line: 88, address: 0x1803a80f3 */     sub_18020DF90(&qword_182813370);
/* line: 89, address: 0x1803a80ff */     sub_18020DF90(&qword_1828131B8);
/* line: 90, address: 0x1803a810b */     sub_18020DF90(&unk_182810F28);
/* line: 91, address: 0x1803a8117 */     sub_18020DF90(&qword_1828257E8);
/* line: 92, address: 0x1803a8123 */     sub_18020DF90(&qword_1827D3858);
/* line: 93, address: 0x1803a812f */     sub_18020DF90(&qword_182807900);
/* line: 94, address: 0x1803a813b */     sub_18020DF90(&qword_182807868);
/* line: 95, address: 0x1803a8147 */     sub_18020DF90(&qword_182807998);
/* line: 96, address: 0x1803a8153 */     sub_18020DF90(&qword_1827D3E98);
/* line: 97, address: 0x1803a8158 */     byte_18297CCD7 = 1;
/* line: 98 */   }
/* line: 99, address: 0x1803a8164 */   v66 = 0i64;
/* line: 100, address: 0x1803a816c */   v67 = 0i64;
/* line: 101, address: 0x1803a8174 */   v5 = *(_QWORD *)(v4 + 24);
/* line: 102, address: 0x1803a817b */   if ( !v5 )
/* line: 103, address: 0x1803a817b */     goto LABEL_114;
/* line: 104, address: 0x1803a8181 */   if ( *(_BYTE *)(v5 + 45) )
/* line: 105 */   {
/* line: 106, address: 0x1803a818e */     if ( *(_BYTE *)(v5 + 24) )
/* line: 107 */     {
/* line: 108, address: 0x1803a81a2 */       v6 = sub_18020E210(qword_1827EB8C8);
/* line: 109, address: 0x1803a81a7 */       v7 = qword_182807868;
/* line: 110 */     }
/* line: 111 */     else
/* line: 112 */     {
/* line: 113, address: 0x1803a8194 */       v6 = sub_18020E210(qword_1827EB8C8);
/* line: 114, address: 0x1803a8199 */       v7 = qword_182807900;
/* line: 115 */     }
/* line: 116, address: 0x1803a81ae */     v8 = v6;
/* line: 117, address: 0x1803a81ba */     sub_18093A5A0(v6, v4, v7, 0i64);
/* line: 118, address: 0x1803a81c2 */     if ( !v3 )
/* line: 119, address: 0x1803a81c2 */       goto LABEL_114;
/* line: 120, address: 0x1803a81d5 */     sub_180CF5940(v3, v8, qword_182810E98);
/* line: 121 */   }
/* line: 122, address: 0x1803a81da */   v9 = *(_QWORD *)(v4 + 24);
/* line: 123, address: 0x1803a81e1 */   if ( !v9 )
/* line: 124, address: 0x1803a81e1 */     goto LABEL_114;
/* line: 125, address: 0x1803a81e7 */   v10 = *(_DWORD *)(v9 + 20);
/* line: 126, address: 0x1803a81ee */   v11 = 0;
/* line: 127, address: 0x1803a81f1 */   v57 = 0;
/* line: 128, address: 0x1803a8201 */   if ( !v3 )
/* line: 129, address: 0x1803a8201 */     goto LABEL_114;
/* line: 130, address: 0x1803a8216 */   sub_180C97960(&v60, v3, qword_182810CE0);
/* line: 131, address: 0x1803a8220 */   v58 = v60;
/* line: 132, address: 0x1803a822b */   v59 = v61;
/* line: 133, address: 0x1803a8263 */   while ( (unsigned __int8)sub_180A70C90(&v58, qword_1827F99D8) )
/* line: 134 */   {
/* line: 135, address: 0x1803a8265 */     v14 = v59;
/* line: 136, address: 0x1803a826d */     if ( !v59 )
/* line: 137, address: 0x1803a892f */       sub_18020E270(v12, 0i64, v13);
/* line: 138, address: 0x1803a8277 */     if ( *(_BYTE *)(v59 + 52) )
/* line: 139, address: 0x1803a827b */       v11 = 1;
/* line: 140, address: 0x1803a827f */     v57 = v11;
/* line: 141, address: 0x1803a828c */     v15 = *(_QWORD *)(v4 + 24);
/* line: 142, address: 0x1803a8293 */     if ( !v15 )
/* line: 143, address: 0x1803a892a */       sub_18020E270(v12, v59, v13);
/* line: 144, address: 0x1803a82a3 */     if ( *(_DWORD *)(v15 + 36) - *(_DWORD *)(v59 + 24) > v10 || *(_BYTE *)(v59 + 52) )
/* line: 145, address: 0x1803a82a9 */       *(_DWORD *)(v59 + 24) += v10;
/* line: 146, address: 0x1803a82ac */     v16 = *(_QWORD *)(v4 + 24);
/* line: 147, address: 0x1803a82b3 */     if ( !v16 )
/* line: 148, address: 0x1803a8925 */       sub_18020E270(v12, v14, v13);
/* line: 149, address: 0x1803a82b9 */     v17 = *(_DWORD *)(v16 + 40);
/* line: 150, address: 0x1803a82bf */     if ( !v14 )
/* line: 151, address: 0x1803a891f */       sub_18020E270(v12, 0i64, v13);
/* line: 152, address: 0x1803a82cc */     if ( v17 - *(_DWORD *)(v14 + 28) > v10 || *(_BYTE *)(v14 + 52) )
/* line: 153, address: 0x1803a82d6 */       *(_DWORD *)(v14 + 28) += v10;
/* line: 154 */   }
/* line: 155, address: 0x1803a82e8 */   nullsub_4(&v58, qword_1827F9938);
/* line: 156, address: 0x1803a82f9 */   v18 = sub_18020E210(qword_1828257E8);
/* line: 157, address: 0x1803a8306 */   sub_180B7C7A0(v18, qword_1828131B8);
/* line: 158, address: 0x1803a830b */   v63 = v18;
/* line: 159, address: 0x1803a8386 */   while ( *(int *)(v3 + 24) > 0 )
/* line: 160 */   {
/* line: 161, address: 0x1803a8395 */     result = sub_1803A75E0(v4, v3);
/* line: 162, address: 0x1803a839a */     v20 = result;
/* line: 163, address: 0x1803a83a0 */     if ( !result )
/* line: 164, address: 0x1803a83a0 */       return result;
/* line: 165, address: 0x1803a83a6 */     v21 = *(_QWORD *)(v4 + 24);
/* line: 166, address: 0x1803a83ad */     if ( v21 )
/* line: 167 */     {
/* line: 168, address: 0x1803a83b3 */       if ( *(_BYTE *)(v21 + 16) )
/* line: 169 */       {
/* line: 170, address: 0x1803a83ff */         v23 = *(_DWORD *)(v20 + 36);
/* line: 171, address: 0x1803a8409 */         if ( !*(_DWORD *)(qword_1827D3E98 + 224) )
/* line: 172, address: 0x1803a8412 */           il2cpp_runtime_class_init(qword_1827D3E98);
/* line: 173, address: 0x1803a8420 */         if ( v23 <= 0 || ((v23 - 1) & v23) != 0 )
/* line: 174 */         {
/* line: 175, address: 0x1803a8428 */           for ( i = 1; i < v23; i *= 2 )
/* line: 176, address: 0x1803a8430 */             ;
/* line: 177, address: 0x1803a8436 */           v23 = i;
/* line: 178 */         }
/* line: 179, address: 0x1803a8438 */         *(_DWORD *)(v20 + 36) = v23;
/* line: 180, address: 0x1803a843b */         a1 = *(unsigned int *)(v20 + 40);
/* line: 181, address: 0x1803a8447 */         if ( (int)a1 <= 0 || (((_DWORD)a1 - 1) & (unsigned int)a1) != 0 )
/* line: 182 */         {
/* line: 183, address: 0x1803a844f */           for ( j = 1; j < (int)a1; j *= 2 )
/* line: 184, address: 0x1803a8451 */             ;
/* line: 185, address: 0x1803a8457 */           a1 = (unsigned int)j;
/* line: 186 */         }
/* line: 187, address: 0x1803a8459 */         *(_DWORD *)(v20 + 40) = a1;
/* line: 188 */       }
/* line: 189, address: 0x1803a83b9 */       else if ( *(_BYTE *)(v21 + 17) )
/* line: 190 */       {
/* line: 191, address: 0x1803a83dd */         *(_DWORD *)(v20 + 36) = 4 * sub_18035B790(a1, 0i64);
/* line: 192, address: 0x1803a83fa */         *(_DWORD *)(v20 + 40) = 4 * sub_18035B790(v22, 0i64);
/* line: 193 */       }
/* line: 194, address: 0x1803a845c */       v26 = *(_QWORD *)(v4 + 24);
/* line: 195, address: 0x1803a8463 */       if ( v26 )
/* line: 196 */       {
/* line: 197, address: 0x1803a8469 */         if ( *(_BYTE *)(v26 + 44) )
/* line: 198 */         {
/* line: 199, address: 0x1803a846f */           v27 = *(_DWORD *)(v20 + 36);
/* line: 200, address: 0x1803a8472 */           v28 = *(_DWORD *)(v20 + 40);
/* line: 201, address: 0x1803a847d */           if ( !*(_DWORD *)(qword_1827D3858 + 224) )
/* line: 202, address: 0x1803a8486 */             il2cpp_runtime_class_init(qword_1827D3858);
/* line: 203, address: 0x1803a8493 */           v29 = sub_18126DBD0(v27, v28, 0i64);
/* line: 204, address: 0x1803a8498 */           *(_DWORD *)(v20 + 40) = v29;
/* line: 205, address: 0x1803a849b */           *(_DWORD *)(v20 + 36) = v29;
/* line: 206 */         }
/* line: 207, address: 0x1803a84a1 */         if ( v18 )
/* line: 208 */         {
/* line: 209, address: 0x1803a84b4 */           sub_180002F30(v18, v20, qword_182813248);
/* line: 210, address: 0x1803a84b9 */           v3 = *(_QWORD *)(v20 + 24);
/* line: 211, address: 0x1803a84c0 */           if ( v3 )
/* line: 212, address: 0x1803a84c0 */             continue;
/* line: 213 */         }
/* line: 214 */       }
/* line: 215 */     }
/* line: 216, address: 0x1803a84c0 */     goto LABEL_114;
/* line: 217 */   }
/* line: 218, address: 0x1803a84d7 */   v30 = sub_18020E210(qword_1827EBA08);
/* line: 219, address: 0x1803a84ea */   sub_18093A5A0(v30, v4, qword_182807998, 0i64);
/* line: 220, address: 0x1803a84f2 */   if ( !v18 )
/* line: 221 */ LABEL_114:
/* line: 222, address: 0x1803a893b */     sub_18020E270(a1, a2, a3);
/* line: 223, address: 0x1803a8505 */   sub_180CF5940(v18, v30, qword_182813370);
/* line: 224, address: 0x1803a8519 */   sub_180C97960(&v60, v18, qword_1828132E0);
/* line: 225, address: 0x1803a8523 */   v66 = v60;
/* line: 226, address: 0x1803a8531 */   v67 = v61;
/* line: 227, address: 0x1803a8576 */   while ( (unsigned __int8)sub_180A70C90(&v66, qword_1827FA338) )
/* line: 228 */   {
/* line: 229, address: 0x1803a857c */     v34 = v67;
/* line: 230, address: 0x1803a8584 */     v68 = v67;
/* line: 231, address: 0x1803a858f */     if ( !v67 )
/* line: 232, address: 0x1803a89a8 */       sub_18020E270(v32, v31, v33);
/* line: 233, address: 0x1803a8595 */     v35 = *(_QWORD *)(v67 + 16);
/* line: 234, address: 0x1803a859c */     if ( !v35 )
/* line: 235, address: 0x1803a89a3 */       sub_18020E270(v32, 0i64, v33);
/* line: 236, address: 0x1803a85b1 */     sub_180C97960(&v69, v35, qword_182810CE0);
/* line: 237, address: 0x1803a85be */     v58 = v69;
/* line: 238, address: 0x1803a85cc */     v59 = v70;
/* line: 239, address: 0x1803a85d2 */     v64 = 0i64;
/* line: 240, address: 0x1803a85e0 */     v65 = &v58;
/* line: 241, address: 0x1803a8603 */     while ( (unsigned __int8)sub_180A70C90(&v58, qword_1827F99D8) )
/* line: 242 */     {
/* line: 243, address: 0x1803a8609 */       v39 = v59;
/* line: 244, address: 0x1803a8611 */       if ( !v59 )
/* line: 245, address: 0x1803a8964 */         sub_18020E270(v37, v36, v38);
/* line: 246, address: 0x1803a861c */       v40 = *(_QWORD *)(v62 + 24);
/* line: 247, address: 0x1803a8620 */       if ( *(_BYTE *)(v59 + 32) )
/* line: 248 */       {
/* line: 249, address: 0x1803a8629 */         if ( !v40 )
/* line: 250, address: 0x1803a894b */           sub_18020E270(v37, v36, v38);
/* line: 251, address: 0x1803a8639 */         if ( *(_DWORD *)(v40 + 40) - *(_DWORD *)(v59 + 24) > v10 || *(_BYTE *)(v59 + 52) )
/* line: 252, address: 0x1803a863f */           *(_DWORD *)(v59 + 24) -= v10;
/* line: 253, address: 0x1803a8642 */         v41 = *(_QWORD *)(v4 + 24);
/* line: 254, address: 0x1803a8649 */         if ( !v41 )
/* line: 255, address: 0x1803a8946 */           sub_18020E270(v37, v36, v38);
/* line: 256, address: 0x1803a864f */         v42 = *(_DWORD *)(v41 + 36);
/* line: 257, address: 0x1803a8655 */         if ( !v39 )
/* line: 258, address: 0x1803a8941 */           sub_18020E270(v37, v36, v38);
/* line: 259 */       }
/* line: 260 */       else
/* line: 261 */       {
/* line: 262, address: 0x1803a8660 */         if ( !v40 )
/* line: 263, address: 0x1803a895f */           sub_18020E270(v37, v36, v38);
/* line: 264, address: 0x1803a8670 */         if ( *(_DWORD *)(v40 + 36) - *(_DWORD *)(v59 + 24) > v10 || *(_BYTE *)(v59 + 52) )
/* line: 265, address: 0x1803a8676 */           *(_DWORD *)(v59 + 24) -= v10;
/* line: 266, address: 0x1803a8679 */         v43 = *(_QWORD *)(v4 + 24);
/* line: 267, address: 0x1803a8680 */         if ( !v43 )
/* line: 268, address: 0x1803a895a */           sub_18020E270(v37, v36, v38);
/* line: 269, address: 0x1803a8686 */         v42 = *(_DWORD *)(v43 + 40);
/* line: 270, address: 0x1803a868c */         if ( !v39 )
/* line: 271, address: 0x1803a8955 */           sub_18020E270(v37, v36, v38);
/* line: 272 */       }
/* line: 273, address: 0x1803a8699 */       if ( v42 - *(_DWORD *)(v39 + 28) > v10 || *(_BYTE *)(v39 + 52) )
/* line: 274, address: 0x1803a869f */         *(_DWORD *)(v39 + 28) -= v10;
/* line: 275, address: 0x1803a86a5 */       if ( v57 )
/* line: 276 */       {
/* line: 277, address: 0x1803a86b1 */         if ( !v34 )
/* line: 278, address: 0x1803a8950 */           sub_18020E270(v37, v36, v38);
/* line: 279, address: 0x1803a86bb */         if ( *(_DWORD *)(v39 + 24) != *(_DWORD *)(v34 + 36) )
/* line: 280 */         {
/* line: 281, address: 0x1803a86bd */           v44 = *(_DWORD *)(v39 + 16);
/* line: 282, address: 0x1803a86d6 */           *(_DWORD *)(v39 + 16) = v44 + sub_18035B7F0(v37, 0i64);
/* line: 283 */         }
/* line: 284, address: 0x1803a86e0 */         if ( *(_DWORD *)(v39 + 28) != *(_DWORD *)(v34 + 40) )
/* line: 285 */         {
/* line: 286, address: 0x1803a86e6 */           v45 = *(_DWORD *)(v39 + 20);
/* line: 287, address: 0x1803a86ff */           *(_DWORD *)(v39 + 20) = v45 + sub_18035B7F0(v37, 0i64);
/* line: 288 */         }
/* line: 289 */       }
/* line: 290 */     }
/* line: 291, address: 0x1803a8711 */     nullsub_4(&v58, qword_1827F9938);
/* line: 292, address: 0x1803a8765 */     if ( !v34 )
/* line: 293, address: 0x1803a899e */       sub_18020E270(v47, v46, v48);
/* line: 294, address: 0x1803a876b */     v49 = *(_QWORD *)(v34 + 24);
/* line: 295, address: 0x1803a8772 */     if ( !v49 )
/* line: 296, address: 0x1803a8999 */       sub_18020E270(v47, 0i64, v48);
/* line: 297, address: 0x1803a8787 */     sub_180C97960(&v69, v49, qword_182810CE0);
/* line: 298, address: 0x1803a8794 */     v58 = v69;
/* line: 299, address: 0x1803a87a2 */     v59 = v70;
/* line: 300, address: 0x1803a87a8 */     *(_QWORD *)&v60 = 0i64;
/* line: 301, address: 0x1803a87b6 */     *((_QWORD *)&v60 + 1) = &v58;
/* line: 302, address: 0x1803a87d3 */     while ( (unsigned __int8)sub_180A70C90(&v58, qword_1827F99D8) )
/* line: 303 */     {
/* line: 304, address: 0x1803a87d9 */       v52 = v59;
/* line: 305, address: 0x1803a87e1 */       if ( !v59 )
/* line: 306, address: 0x1803a898e */         sub_18020E270(0i64, v50, v51);
/* line: 307, address: 0x1803a87ec */       v53 = *(_QWORD *)(v62 + 24);
/* line: 308, address: 0x1803a87f0 */       if ( *(_BYTE *)(v59 + 32) )
/* line: 309 */       {
/* line: 310, address: 0x1803a87f9 */         if ( !v53 )
/* line: 311, address: 0x1803a897a */           sub_18020E270(v59, v50, v51);
/* line: 312, address: 0x1803a8809 */         if ( *(_DWORD *)(v53 + 40) - *(_DWORD *)(v59 + 24) > v10 || *(_BYTE *)(v59 + 52) )
/* line: 313, address: 0x1803a880f */           *(_DWORD *)(v59 + 24) -= v10;
/* line: 314, address: 0x1803a8812 */         v54 = *(_QWORD *)(v4 + 24);
/* line: 315, address: 0x1803a8819 */         if ( !v54 )
/* line: 316, address: 0x1803a8975 */           sub_18020E270(v52, v50, v51);
/* line: 317, address: 0x1803a881f */         v55 = *(_DWORD *)(v54 + 36);
/* line: 318, address: 0x1803a8825 */         if ( !v52 )
/* line: 319, address: 0x1803a8970 */           sub_18020E270(0i64, v50, v51);
/* line: 320 */       }
/* line: 321 */       else
/* line: 322 */       {
/* line: 323, address: 0x1803a8830 */         if ( !v53 )
/* line: 324, address: 0x1803a8989 */           sub_18020E270(v59, v50, v51);
/* line: 325, address: 0x1803a8840 */         if ( *(_DWORD *)(v53 + 36) - *(_DWORD *)(v59 + 24) > v10 || *(_BYTE *)(v59 + 52) )
/* line: 326, address: 0x1803a8846 */           *(_DWORD *)(v59 + 24) -= v10;
/* line: 327, address: 0x1803a8849 */         v56 = *(_QWORD *)(v4 + 24);
/* line: 328, address: 0x1803a8850 */         if ( !v56 )
/* line: 329, address: 0x1803a8984 */           sub_18020E270(v52, v50, v51);
/* line: 330, address: 0x1803a8856 */         v55 = *(_DWORD *)(v56 + 40);
/* line: 331, address: 0x1803a885c */         if ( !v52 )
/* line: 332, address: 0x1803a897f */           sub_18020E270(0i64, v50, v51);
/* line: 333 */       }
/* line: 334, address: 0x1803a8869 */       if ( v55 - *(_DWORD *)(v52 + 28) > v10 || *(_BYTE *)(v52 + 52) )
/* line: 335, address: 0x1803a8873 */         *(_DWORD *)(v52 + 28) -= v10;
/* line: 336 */     }
/* line: 337, address: 0x1803a8885 */     nullsub_4(&v58, qword_1827F9938);
/* line: 338 */   }
/* line: 339, address: 0x1803a88d9 */   nullsub_4(&v66, qword_1827FA298);
/* line: 340, address: 0x1803a8904 */   return v63;
/* line: 341 */ }