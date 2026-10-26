/* line: 0, address: 0x1803a8db0 */ __int64 __fastcall sub_1803A8DB0(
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
/* line: 15 */         unsigned __int8 a15)
/* line: 16 */ {
/* line: 17 */   int v15; // ebp
/* line: 18 */   int v16; // r14d
/* line: 19 */   __int64 v17; // r13
/* line: 20 */   __int64 v18; // rbx
/* line: 21 */   unsigned int v19; // r15d
/* line: 22 */   __int64 v20; // rax
/* line: 23 */   __int64 v21; // rax
/* line: 24 */   _DWORD *v22; // rdi
/* line: 25 */   int v23; // esi
/* line: 26 */   int v24; // r12d
/* line: 27 */   __int64 v25; // rdx
/* line: 28 */   int v26; // r12d
/* line: 29 */   __int64 v27; // rcx
/* line: 30 */   int v28; // eax
/* line: 31 */   int v29; // r12d
/* line: 32 */   __int64 v30; // rdx
/* line: 33 */   int v31; // r12d
/* line: 34 */   __int64 v32; // rcx
/* line: 35 */   unsigned int v33; // eax
/* line: 36 */   int v35; // [rsp+B8h] [rbp+60h]
/* line: 37 */ 
/* line: 38, address: 0x1803a8dc6 */   v15 = a3;
/* line: 39, address: 0x1803a8dc9 */   v16 = a2;
/* line: 40, address: 0x1803a8dcc */   v17 = a1;
/* line: 41, address: 0x1803a8dcf */   if ( !byte_18297CCCF )
/* line: 42 */   {
/* line: 43, address: 0x1803a8dd8 */     sub_18020DF90(&unk_182810F28);
/* line: 44, address: 0x1803a8de4 */     sub_18020DF90(&qword_182810FB8);
/* line: 45, address: 0x1803a8df0 */     sub_18020DF90(&qword_1827D3858);
/* line: 46, address: 0x1803a8df5 */     byte_18297CCCF = 1;
/* line: 47 */   }
/* line: 48, address: 0x1803a8dfc */   v18 = *(_QWORD *)(v17 + 48);
/* line: 49, address: 0x1803a8e17 */   if ( !v18 )
/* line: 50, address: 0x1803a8e17 */     goto LABEL_35;
/* line: 51, address: 0x1803a8e1d */   *(_QWORD *)(v18 + 44) = 0x7FFFFFFFi64;
/* line: 52, address: 0x1803a8e25 */   v19 = 0;
/* line: 53, address: 0x1803a8e28 */   v20 = *(_QWORD *)(v17 + 40);
/* line: 54, address: 0x1803a8e2f */   if ( !v20 )
/* line: 55, address: 0x1803a8e2f */     goto LABEL_35;
/* line: 56, address: 0x1803a8e38 */   v35 = *(_DWORD *)(v20 + 24);
/* line: 57, address: 0x1803a8e3e */   if ( v35 > 0 )
/* line: 58 */   {
/* line: 59, address: 0x1803a8e50 */     while ( 1 )
/* line: 60 */     {
/* line: 61, address: 0x1803a8e50 */       a1 = *(_QWORD *)(v17 + 40);
/* line: 62, address: 0x1803a8e57 */       if ( !a1 )
/* line: 63, address: 0x1803a8e57 */         break;
/* line: 64, address: 0x1803a8e67 */       v21 = sub_180CA5080(a1, v19, qword_182810FB8);
/* line: 65, address: 0x1803a8e6c */       v22 = (_DWORD *)v21;
/* line: 66, address: 0x1803a8e72 */       if ( !v21 )
/* line: 67, address: 0x1803a8e72 */         break;
/* line: 68, address: 0x1803a8e85 */       v23 = *(_DWORD *)(v21 + 24) * *(_DWORD *)(v21 + 28) - v15 * v16;
/* line: 69, address: 0x1803a8e90 */       if ( *(_DWORD *)(v21 + 24) >= v16 && *(_DWORD *)(v21 + 28) >= v15 )
/* line: 70 */       {
/* line: 71, address: 0x1803a8e99 */         v24 = *(_DWORD *)(v21 + 24);
/* line: 72, address: 0x1803a8e9d */         if ( !*(_DWORD *)(qword_1827D3858 + 224) )
/* line: 73, address: 0x1803a8ea6 */           il2cpp_runtime_class_init();
/* line: 74, address: 0x1803a8eb2 */         v25 = (unsigned int)(v15 - v22[7]);
/* line: 75, address: 0x1803a8eb4 */         if ( v15 - v22[7] < 0 )
/* line: 76, address: 0x1803a8eb4 */           v25 = (unsigned int)(v22[7] - v15);
/* line: 77, address: 0x1803a8eb7 */         v26 = v24 - v16;
/* line: 78, address: 0x1803a8ebd */         v27 = (unsigned int)-v26;
/* line: 79, address: 0x1803a8ebf */         if ( v26 > 0 )
/* line: 80, address: 0x1803a8ebf */           v27 = (unsigned int)v26;
/* line: 81, address: 0x1803a8ec6 */         v28 = sub_18126DC50(v27, v25, 0i64);
/* line: 82, address: 0x1803a8ed7 */         if ( v23 < *(_DWORD *)(v18 + 44) || v23 == *(_DWORD *)(v18 + 44) && v28 < *(_DWORD *)(v18 + 48) )
/* line: 83 */         {
/* line: 84, address: 0x1803a8edc */           *(_DWORD *)(v18 + 16) = v22[4];
/* line: 85, address: 0x1803a8ee2 */           *(_DWORD *)(v18 + 20) = v22[5];
/* line: 86, address: 0x1803a8ee5 */           *(_DWORD *)(v18 + 24) = v16;
/* line: 87, address: 0x1803a8ee9 */           *(_DWORD *)(v18 + 28) = v15;
/* line: 88, address: 0x1803a8eec */           *(_DWORD *)(v18 + 48) = v28;
/* line: 89, address: 0x1803a8eef */           *(_DWORD *)(v18 + 44) = v23;
/* line: 90, address: 0x1803a8ef2 */           *(_BYTE *)(v18 + 32) = 0;
/* line: 91 */         }
/* line: 92 */       }
/* line: 93, address: 0x1803a8f0a */       if ( (a15 & *(_BYTE *)(v17 + 24)) != 0 && v22[6] >= v15 && v22[7] >= v16 )
/* line: 94 */       {
/* line: 95, address: 0x1803a8f13 */         v29 = v22[6];
/* line: 96, address: 0x1803a8f17 */         if ( !*(_DWORD *)(qword_1827D3858 + 224) )
/* line: 97, address: 0x1803a8f20 */           il2cpp_runtime_class_init();
/* line: 98, address: 0x1803a8f2d */         v30 = (unsigned int)(v16 - v22[7]);
/* line: 99, address: 0x1803a8f2f */         if ( v16 - v22[7] < 0 )
/* line: 100, address: 0x1803a8f2f */           v30 = (unsigned int)(v22[7] - v16);
/* line: 101, address: 0x1803a8f32 */         v31 = v29 - v15;
/* line: 102, address: 0x1803a8f38 */         v32 = (unsigned int)-v31;
/* line: 103, address: 0x1803a8f3a */         if ( v31 > 0 )
/* line: 104, address: 0x1803a8f3a */           v32 = (unsigned int)v31;
/* line: 105, address: 0x1803a8f41 */         v33 = sub_18126DC50(v32, v30, 0i64);
/* line: 106, address: 0x1803a8f46 */         a2 = v33;
/* line: 107, address: 0x1803a8f52 */         if ( v23 < *(_DWORD *)(v18 + 44) || v23 == *(_DWORD *)(v18 + 44) && (signed int)v33 < *(_DWORD *)(v18 + 48) )
/* line: 108 */         {
/* line: 109, address: 0x1803a8f57 */           *(_DWORD *)(v18 + 16) = v22[4];
/* line: 110, address: 0x1803a8f5d */           *(_DWORD *)(v18 + 20) = v22[5];
/* line: 111, address: 0x1803a8f60 */           *(_DWORD *)(v18 + 24) = v15;
/* line: 112, address: 0x1803a8f63 */           *(_DWORD *)(v18 + 28) = v16;
/* line: 113, address: 0x1803a8f67 */           *(_DWORD *)(v18 + 48) = v33;
/* line: 114, address: 0x1803a8f6a */           *(_DWORD *)(v18 + 44) = v23;
/* line: 115, address: 0x1803a8f6d */           *(_BYTE *)(v18 + 32) = 1;
/* line: 116 */         }
/* line: 117 */       }
/* line: 118, address: 0x1803a8f79 */       if ( (int)++v19 >= v35 )
/* line: 119, address: 0x1803a8f79 */         return v18;
/* line: 120 */     }
/* line: 121 */ LABEL_35:
/* line: 122, address: 0x1803a8fa1 */     sub_18020E270(a1, a2, a3);
/* line: 123 */   }
/* line: 124, address: 0x1803a8f7f */   return v18;
/* line: 125 */ }