/* line: 0, address: 0x18056f2a0 */ __int64 __fastcall sub_18056F2A0(__int64 a1, __int64 a2, __int64 a3)
/* line: 1 */ {
/* line: 2 */   __int64 v3; // rdi
/* line: 3 */   __int64 v4; // rbx
/* line: 4 */   __int64 v5; // rbx
/* line: 5 */   __int64 v6; // rbx
/* line: 6 */   __int64 v7; // rbp
/* line: 7 */   unsigned int v8; // esi
/* line: 8 */   unsigned int v9; // r14d
/* line: 9 */   int v10; // r12d
/* line: 10 */   char v11; // r15
/* line: 11 */   int v12; // ebx
/* line: 12 */   int v13; // ebx
/* line: 13 */   __int64 v14; // rbx
/* line: 14 */   __int64 v15; // r9
/* line: 15 */ 
/* line: 16, address: 0x18056f2ae */   v3 = a2;
/* line: 17, address: 0x18056f2b1 */   v4 = a1;
/* line: 18, address: 0x18056f2b4 */   if ( !byte_18297D71A )
/* line: 19 */   {
/* line: 20, address: 0x18056f2bd */     sub_18020DF90(&qword_182813248);
/* line: 21, address: 0x18056f2c9 */     sub_18020DF90(&qword_182810BB8);
/* line: 22, address: 0x18056f2d5 */     sub_18020DF90(&qword_1828131B8);
/* line: 23, address: 0x18056f2e1 */     sub_18020DF90(&qword_1828257E8);
/* line: 24, address: 0x18056f2ed */     sub_18020DF90(&qword_1827D3858);
/* line: 25, address: 0x18056f2f9 */     sub_18020DF90(&qword_1827D3E98);
/* line: 26, address: 0x18056f305 */     sub_18020DF90(&qword_1827E2AC8);
/* line: 27, address: 0x18056f30a */     byte_18297D71A = 1;
/* line: 28 */   }
/* line: 29, address: 0x18056f311 */   v5 = *(_QWORD *)(v4 + 88);
/* line: 30, address: 0x18056f327 */   if ( !v5 )
/* line: 31, address: 0x18056f327 */     goto LABEL_54;
/* line: 32, address: 0x18056f334 */   v6 = *(_QWORD *)(v5 + 32);
/* line: 33, address: 0x18056f347 */   v7 = sub_18020E210(qword_1828257E8);
/* line: 34, address: 0x18056f34a */   sub_180B7C7A0(v7, qword_1828131B8);
/* line: 35, address: 0x18056f352 */   if ( !v3 )
/* line: 36, address: 0x18056f352 */     goto LABEL_54;
/* line: 37, address: 0x18056f358 */   v8 = *(_DWORD *)(v3 + 24);
/* line: 38, address: 0x18056f35b */   v9 = *(_DWORD *)(v3 + 28);
/* line: 39, address: 0x18056f362 */   if ( !v6 )
/* line: 40, address: 0x18056f362 */     goto LABEL_54;
/* line: 41, address: 0x18056f371 */   v10 = *(_DWORD *)(v6 + 20);
/* line: 42, address: 0x18056f368 */   if ( *(_BYTE *)(v3 + 52) )
/* line: 43 */   {
/* line: 44, address: 0x18056f380 */     v9 += v10;
/* line: 45, address: 0x18056f388 */     v8 += v10;
/* line: 46 */   }
/* line: 47, address: 0x18056f38b */   if ( *(_BYTE *)(v6 + 16) )
/* line: 48 */   {
/* line: 49, address: 0x18056f45e */     if ( !*(_DWORD *)(qword_1827D3E98 + 224) )
/* line: 50, address: 0x18056f467 */       il2cpp_runtime_class_init(qword_1827D3E98);
/* line: 51, address: 0x18056f47a */     v8 = sub_1803A6E60(v8, 0i64);
/* line: 52, address: 0x18056f481 */     v9 = sub_1803A6E60(v9, 0i64);
/* line: 53 */   }
/* line: 54, address: 0x18056f395 */   else if ( *(_BYTE *)(v6 + 17) )
/* line: 55 */   {
/* line: 56, address: 0x18056f3ab */     v11 = byte_18297C832;
/* line: 57, address: 0x18056f3be */     if ( !byte_18297C832 )
/* line: 58 */     {
/* line: 59, address: 0x18056f3c7 */       sub_18020DF90(&qword_1827D3858);
/* line: 60, address: 0x18056f3cc */       v11 = 1;
/* line: 61, address: 0x18056f3cf */       byte_18297C832 = 1;
/* line: 62 */     }
/* line: 63, address: 0x18056f3dd */     if ( !*(_DWORD *)(qword_1827D3858 + 224) )
/* line: 64 */     {
/* line: 65, address: 0x18056f3e6 */       il2cpp_runtime_class_init(qword_1827D3858);
/* line: 66, address: 0x18056f3eb */       v11 = byte_18297C832;
/* line: 67 */     }
/* line: 68, address: 0x18056f407 */     v8 = 4 * (int)sub_1802D4FC8();
/* line: 69, address: 0x18056f41a */     if ( !v11 )
/* line: 70 */     {
/* line: 71, address: 0x18056f423 */       sub_18020DF90(&qword_1827D3858);
/* line: 72, address: 0x18056f428 */       byte_18297C832 = 1;
/* line: 73 */     }
/* line: 74, address: 0x18056f436 */     if ( !*(_DWORD *)(qword_1827D3858 + 224) )
/* line: 75, address: 0x18056f43f */       il2cpp_runtime_class_init(qword_1827D3858);
/* line: 76, address: 0x18056f451 */     v9 = 4 * (int)sub_1802D4FC8();
/* line: 77 */   }
/* line: 78, address: 0x18056f484 */   if ( *(_BYTE *)(v6 + 44) )
/* line: 79 */   {
/* line: 80, address: 0x18056f491 */     if ( !*(_DWORD *)(qword_1827D3858 + 224) )
/* line: 81, address: 0x18056f49a */       il2cpp_runtime_class_init(qword_1827D3858);
/* line: 82, address: 0x18056f4ac */     v8 = sub_18126DBD0(v8, v9, 0i64);
/* line: 83, address: 0x18056f4ae */     v9 = v8;
/* line: 84 */   }
/* line: 85, address: 0x18056f4b1 */   if ( *(_BYTE *)(v3 + 52) )
/* line: 86 */   {
/* line: 87, address: 0x18056f4c7 */     if ( !*(_BYTE *)(v6 + 16) && !*(_BYTE *)(v6 + 44) && !*(_BYTE *)(v6 + 17) )
/* line: 88 */     {
/* line: 89, address: 0x18056f4cd */       v8 -= v10;
/* line: 90, address: 0x18056f4d0 */       v9 -= v10;
/* line: 91 */     }
/* line: 92, address: 0x18056f4da */     v12 = *(_DWORD *)(v3 + 16);
/* line: 93, address: 0x18056f4ed */     if ( !byte_18297C831 )
/* line: 94 */     {
/* line: 95, address: 0x18056f4f6 */       sub_18020DF90(&qword_1827D3858);
/* line: 96, address: 0x18056f4fb */       byte_18297C831 = 1;
/* line: 97 */     }
/* line: 98, address: 0x18056f509 */     if ( !*(_DWORD *)(qword_1827D3858 + 224) )
/* line: 99, address: 0x18056f512 */       il2cpp_runtime_class_init(qword_1827D3858);
/* line: 100, address: 0x18056f52a */     *(_DWORD *)(v3 + 16) = v12 + (int)sub_1802D508C();
/* line: 101, address: 0x18056f534 */     v13 = *(_DWORD *)(v3 + 20);
/* line: 102, address: 0x18056f542 */     if ( !byte_18297C831 )
/* line: 103 */     {
/* line: 104, address: 0x18056f54b */       sub_18020DF90(&qword_1827D3858);
/* line: 105, address: 0x18056f550 */       byte_18297C831 = 1;
/* line: 106 */     }
/* line: 107, address: 0x18056f55e */     if ( !*(_DWORD *)(qword_1827D3858 + 224) )
/* line: 108, address: 0x18056f567 */       il2cpp_runtime_class_init(qword_1827D3858);
/* line: 109, address: 0x18056f57a */     *(_DWORD *)(v3 + 20) = v13 + (int)sub_1802D508C();
/* line: 110 */   }
/* line: 111, address: 0x18056f58e */   v14 = sub_18020E210(qword_1827E2AC8);
/* line: 112, address: 0x18056f591 */   sub_1803AC2C0(v14);
/* line: 113, address: 0x18056f5a3 */   if ( !v14 )
/* line: 114, address: 0x18056f5a3 */     goto LABEL_54;
/* line: 115, address: 0x18056f5a9 */   a1 = *(_QWORD *)(v14 + 16);
/* line: 116, address: 0x18056f5ad */   *(_DWORD *)(v14 + 36) = v8;
/* line: 117, address: 0x18056f5b0 */   *(_DWORD *)(v14 + 40) = v9;
/* line: 118, address: 0x18056f5b4 */   *(_DWORD *)(v14 + 32) = 1065353216;
/* line: 119, address: 0x18056f5be */   if ( !a1 )
/* line: 120, address: 0x18056f5be */     goto LABEL_54;
/* line: 121, address: 0x18056f5c4 */   v15 = qword_182810BB8;
/* line: 122, address: 0x18056f5cb */   ++*(_DWORD *)(a1 + 28);
/* line: 123, address: 0x18056f5ce */   a2 = *(_QWORD *)(a1 + 16);
/* line: 124, address: 0x18056f5d2 */   a3 = *(int *)(a1 + 24);
/* line: 125, address: 0x18056f5d9 */   if ( !a2 )
/* line: 126, address: 0x18056f5d9 */     goto LABEL_54;
/* line: 127, address: 0x18056f5e3 */   if ( (unsigned int)a3 < *(_DWORD *)(a2 + 24) )
/* line: 128 */   {
/* line: 129, address: 0x18056f602 */     *(_DWORD *)(a1 + 24) = a3 + 1;
/* line: 130, address: 0x18056f60c */     if ( (unsigned int)a3 >= *(_DWORD *)(a2 + 24) )
/* line: 131, address: 0x18056f60c */       goto LABEL_55;
/* line: 132, address: 0x18056f616 */     *(_QWORD *)(a2 + 8 * a3 + 32) = v3;
/* line: 133, address: 0x18056f622 */     sub_18020D3E0(a2 + 8 * (a3 + 4), v3);
/* line: 134 */   }
/* line: 135 */   else
/* line: 136 */   {
/* line: 137, address: 0x18056f5f7 */     sub_180CED120(a1, v3, *(_QWORD *)(*(_QWORD *)(*(_QWORD *)(v15 + 32) + 192i64) + 112i64));
/* line: 138 */   }
/* line: 139, address: 0x18056f641 */   if ( !v7 || (a3 = qword_182813248, ++*(_DWORD *)(v7 + 28), a1 = *(_QWORD *)(v7 + 16), a2 = *(int *)(v7 + 24), !a1) )
/* line: 140 */ LABEL_54:
/* line: 141, address: 0x18056f69d */     sub_18020E270(a1, a2, a3);
/* line: 142, address: 0x18056f646 */   if ( (unsigned int)a2 < *(_DWORD *)(a1 + 24) )
/* line: 143 */   {
/* line: 144, address: 0x18056f667 */     *(_DWORD *)(v7 + 24) = a2 + 1;
/* line: 145, address: 0x18056f66d */     if ( (unsigned int)a2 < *(_DWORD *)(a1 + 24) )
/* line: 146 */     {
/* line: 147, address: 0x18056f66f */       *(_QWORD *)(a1 + 8 * a2 + 32) = v14;
/* line: 148, address: 0x18056f67f */       sub_18020D3E0(a1 + 8 * a2 + 32, v14);
/* line: 149, address: 0x18056f67f */       return v7;
/* line: 150 */     }
/* line: 151 */ LABEL_55:
/* line: 152, address: 0x18056f6a3 */     sub_18020E260(a1, a2, a3, v15);
/* line: 153 */   }
/* line: 154, address: 0x18056f65d */   sub_180CED120(v7, v14, *(_QWORD *)(*(_QWORD *)(*(_QWORD *)(a3 + 32) + 192i64) + 112i64));
/* line: 155, address: 0x18056f684 */   return v7;
/* line: 156 */ }