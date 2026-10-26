/* line: 0, address: 0x1803a8fb0 */ __int64 __fastcall sub_1803A8FB0(
/* line: 1 */         __int64 a1,
/* line: 2 */         __int64 a2,
/* line: 3 */         __int64 a3,
/* line: 4 */         __int64 a4,
/* line: 5 */         __int64 a5,
/* line: 6 */         __int64 a6,
/* line: 7 */         __int64 a7,
/* line: 8 */         __int64 a8,
/* line: 9 */         __int64 a9,
/* line: 10 */         __int64 a10,
/* line: 11 */         __int64 a11,
/* line: 12 */         __int64 a12,
/* line: 13 */         __int64 a13,
/* line: 14 */         __int64 a14,
/* line: 15 */         __int64 a15,
/* line: 16 */         __int64 a16,
/* line: 17 */         unsigned __int8 a17)
/* line: 18 */ {
/* line: 19 */   int v17; // r14d
/* line: 20 */   int v18; // r15d
/* line: 21 */   __int64 v19; // rbp
/* line: 22 */   __int64 v20; // rbx
/* line: 23 */   unsigned int v21; // r12d
/* line: 24 */   __int64 v22; // rax
/* line: 25 */   __int64 v23; // rax
/* line: 26 */   _DWORD *v24; // rbp
/* line: 27 */   int v25; // r13d
/* line: 28 */   int v26; // esi
/* line: 29 */   int v27; // r13d
/* line: 30 */   unsigned int v28; // edi
/* line: 31 */   int v29; // r13d
/* line: 32 */   int v30; // eax
/* line: 33 */   int v31; // r13d
/* line: 34 */   int v32; // esi
/* line: 35 */   int v33; // r13d
/* line: 36 */   unsigned int v34; // edi
/* line: 37 */   int v35; // r13d
/* line: 38 */   unsigned int v36; // eax
/* line: 39 */   int v38; // [rsp+88h] [rbp+20h]
/* line: 40 */ 
/* line: 41, address: 0x1803a8fcb */   v17 = a3;
/* line: 42, address: 0x1803a8fce */   v18 = a2;
/* line: 43, address: 0x1803a8fd1 */   v19 = a1;
/* line: 44, address: 0x1803a8fd4 */   if ( !byte_18297CCCE )
/* line: 45 */   {
/* line: 46, address: 0x1803a8fdd */     sub_18020DF90(&unk_182810F28);
/* line: 47, address: 0x1803a8fe9 */     sub_18020DF90(&qword_182810FB8);
/* line: 48, address: 0x1803a8ff5 */     sub_18020DF90(&qword_1827D3858);
/* line: 49, address: 0x1803a8ffa */     byte_18297CCCE = 1;
/* line: 50 */   }
/* line: 51, address: 0x1803a9001 */   v20 = *(_QWORD *)(v19 + 48);
/* line: 52, address: 0x1803a901c */   if ( !v20 )
/* line: 53, address: 0x1803a901c */     goto LABEL_35;
/* line: 54, address: 0x1803a9022 */   v21 = 0;
/* line: 55, address: 0x1803a9025 */   *(_DWORD *)(v20 + 48) = 0x7FFFFFFF;
/* line: 56, address: 0x1803a902c */   *(_DWORD *)(v20 + 44) = 0;
/* line: 57, address: 0x1803a9030 */   v22 = *(_QWORD *)(v19 + 40);
/* line: 58, address: 0x1803a9037 */   if ( !v22 )
/* line: 59, address: 0x1803a9037 */     goto LABEL_35;
/* line: 60, address: 0x1803a9040 */   v38 = *(_DWORD *)(v22 + 24);
/* line: 61, address: 0x1803a9046 */   if ( v38 > 0 )
/* line: 62 */   {
/* line: 63, address: 0x1803a9050 */     while ( 1 )
/* line: 64 */     {
/* line: 65, address: 0x1803a9050 */       a1 = *(_QWORD *)(v19 + 40);
/* line: 66, address: 0x1803a9057 */       if ( !a1 )
/* line: 67, address: 0x1803a9057 */         break;
/* line: 68, address: 0x1803a9067 */       v23 = sub_180CA5080(a1, v21, qword_182810FB8);
/* line: 69, address: 0x1803a906c */       v24 = (_DWORD *)v23;
/* line: 70, address: 0x1803a9072 */       if ( !v23 )
/* line: 71, address: 0x1803a9072 */         break;
/* line: 72, address: 0x1803a9086 */       if ( *(_DWORD *)(v23 + 24) >= v18 && *(_DWORD *)(v23 + 28) >= v17 )
/* line: 73 */       {
/* line: 74, address: 0x1803a908f */         v25 = *(_DWORD *)(v23 + 24);
/* line: 75, address: 0x1803a9093 */         if ( !*(_DWORD *)(qword_1827D3858 + 224) )
/* line: 76, address: 0x1803a909c */           il2cpp_runtime_class_init();
/* line: 77, address: 0x1803a90a9 */         v26 = v17 - v24[7];
/* line: 78, address: 0x1803a90ab */         if ( v26 < 0 )
/* line: 79, address: 0x1803a90ab */           v26 = v24[7] - v17;
/* line: 80, address: 0x1803a90ae */         v27 = v25 - v18;
/* line: 81, address: 0x1803a90b6 */         v28 = -v27;
/* line: 82, address: 0x1803a90b8 */         if ( v27 > 0 )
/* line: 83, address: 0x1803a90b8 */           v28 = v27;
/* line: 84, address: 0x1803a90cd */         v29 = sub_18126DC50(v28, (unsigned int)v26, 0i64);
/* line: 85, address: 0x1803a90d0 */         v30 = sub_18126DBD0(v28, (unsigned int)v26, 0i64);
/* line: 86, address: 0x1803a90e2 */         if ( v30 < *(_DWORD *)(v20 + 48) || v30 == *(_DWORD *)(v20 + 48) && v29 < *(_DWORD *)(v20 + 44) )
/* line: 87 */         {
/* line: 88, address: 0x1803a90e7 */           *(_DWORD *)(v20 + 16) = v24[4];
/* line: 89, address: 0x1803a90ed */           *(_DWORD *)(v20 + 20) = v24[5];
/* line: 90, address: 0x1803a90f0 */           *(_DWORD *)(v20 + 24) = v18;
/* line: 91, address: 0x1803a90f4 */           *(_DWORD *)(v20 + 28) = v17;
/* line: 92, address: 0x1803a90f8 */           *(_DWORD *)(v20 + 44) = v29;
/* line: 93, address: 0x1803a90fc */           *(_DWORD *)(v20 + 48) = v30;
/* line: 94, address: 0x1803a90ff */           *(_BYTE *)(v20 + 32) = 0;
/* line: 95 */         }
/* line: 96 */       }
/* line: 97, address: 0x1803a9127 */       if ( (a17 & *(_BYTE *)(a14 + 24)) != 0 && v24[6] >= v17 && v24[7] >= v18 )
/* line: 98 */       {
/* line: 99, address: 0x1803a9130 */         v31 = v24[6];
/* line: 100, address: 0x1803a9134 */         if ( !*(_DWORD *)(qword_1827D3858 + 224) )
/* line: 101, address: 0x1803a913d */           il2cpp_runtime_class_init();
/* line: 102, address: 0x1803a914a */         v32 = v18 - v24[7];
/* line: 103, address: 0x1803a914c */         if ( v32 < 0 )
/* line: 104, address: 0x1803a914c */           v32 = v24[7] - v18;
/* line: 105, address: 0x1803a914f */         v33 = v31 - v17;
/* line: 106, address: 0x1803a9157 */         v34 = -v33;
/* line: 107, address: 0x1803a9159 */         if ( v33 > 0 )
/* line: 108, address: 0x1803a9159 */           v34 = v33;
/* line: 109, address: 0x1803a916e */         v35 = sub_18126DC50(v34, (unsigned int)v32, 0i64);
/* line: 110, address: 0x1803a9171 */         v36 = sub_18126DBD0(v34, (unsigned int)v32, 0i64);
/* line: 111, address: 0x1803a9176 */         a2 = v36;
/* line: 112, address: 0x1803a9183 */         if ( (signed int)v36 < *(_DWORD *)(v20 + 48) || v36 == *(_DWORD *)(v20 + 48) && v35 < *(_DWORD *)(v20 + 44) )
/* line: 113 */         {
/* line: 114, address: 0x1803a9188 */           *(_DWORD *)(v20 + 16) = v24[4];
/* line: 115, address: 0x1803a918e */           *(_DWORD *)(v20 + 20) = v24[5];
/* line: 116, address: 0x1803a9191 */           *(_DWORD *)(v20 + 24) = v17;
/* line: 117, address: 0x1803a9195 */           *(_DWORD *)(v20 + 28) = v18;
/* line: 118, address: 0x1803a9199 */           *(_DWORD *)(v20 + 44) = v35;
/* line: 119, address: 0x1803a919d */           *(_DWORD *)(v20 + 48) = v36;
/* line: 120, address: 0x1803a91a0 */           *(_BYTE *)(v20 + 32) = 1;
/* line: 121 */         }
/* line: 122 */       }
/* line: 123, address: 0x1803a91a4 */       v19 = a14;
/* line: 124, address: 0x1803a91b1 */       if ( (int)++v21 >= v38 )
/* line: 125, address: 0x1803a91b1 */         return v20;
/* line: 126 */     }
/* line: 127 */ LABEL_35:
/* line: 128, address: 0x1803a91d9 */     sub_18020E270(a1, a2, a3);
/* line: 129 */   }
/* line: 130, address: 0x1803a91b7 */   return v20;
/* line: 131 */ }