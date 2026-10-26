/* line: 0, address: 0x1803a6e80 */ __int64 sub_1803A6E80()
/* line: 1 */ {
/* line: 2 */   __int64 v0; // rbx
/* line: 3 */   __int64 v1; // rcx
/* line: 4 */   __int64 v2; // rdx
/* line: 5 */   int i; // r15d
/* line: 6 */   int j; // ebx
/* line: 7 */   __int64 v5; // rcx
/* line: 8 */   int v6; // edi
/* line: 9 */   __int64 v7; // rdx
/* line: 10 */   __int64 v8; // rcx
/* line: 11 */   int v9; // esi
/* line: 12 */   float v10; // xmm6_4
/* line: 13 */   float v11; // xmm0_4
/* line: 14 */   float v12; // xmm6_4
/* line: 15 */   int v13; // eax
/* line: 16 */   __int64 v14; // r8
/* line: 17 */   __int64 v15; // rcx
/* line: 18 */   int v16; // ebp
/* line: 19 */   __int64 v17; // rcx
/* line: 20 */   __int64 v18; // rax
/* line: 21 */   __int64 v19; // rsi
/* line: 22 */   __int64 v20; // rdi
/* line: 23 */   __int64 v21; // rbx
/* line: 24 */   __int128 v23; // [rsp+20h] [rbp-88h]
/* line: 25 */   __int128 v24; // [rsp+40h] [rbp-68h] BYREF
/* line: 26 */   int v25; // [rsp+50h] [rbp-58h]
/* line: 27 */ 
/* line: 28, address: 0x1803a6eaf */   if ( !byte_18297CCDA )
/* line: 29 */   {
/* line: 30, address: 0x1803a6eb8 */     sub_18020DF90(&qword_1827EC368);
/* line: 31, address: 0x1803a6ec4 */     sub_18020DF90(&qword_1827D5378);
/* line: 32, address: 0x1803a6ed0 */     sub_18020DF90(&qword_1827D54B8);
/* line: 33, address: 0x1803a6edc */     sub_18020DF90(&qword_1827D52D8);
/* line: 34, address: 0x1803a6ee8 */     sub_18020DF90(&qword_1827C5518);
/* line: 35, address: 0x1803a6ef4 */     sub_18020DF90(&qword_1827D3858);
/* line: 36, address: 0x1803a6f00 */     sub_18020DF90(&qword_1827D3E98);
/* line: 37, address: 0x1803a6f0c */     sub_18020DF90(&qword_1827E79D0);
/* line: 38, address: 0x1803a6f18 */     sub_18020DF90(&qword_1827D9508);
/* line: 39, address: 0x1803a6f1d */     byte_18297CCDA = 1;
/* line: 40 */   }
/* line: 41, address: 0x1803a6f3a */   v0 = sub_18020E210(qword_1827C5518);
/* line: 42, address: 0x1803a6f3d */   sub_180B7C7A0(v0, qword_1827D52D8);
/* line: 43, address: 0x1803a6f42 */   v1 = qword_1827D3E98;
/* line: 44, address: 0x1803a6f49 */   if ( !*(_DWORD *)(qword_1827D3E98 + 224) )
/* line: 45 */   {
/* line: 46, address: 0x1803a6f52 */     il2cpp_runtime_class_init(qword_1827D3E98);
/* line: 47, address: 0x1803a6f57 */     v1 = qword_1827D3E98;
/* line: 48 */   }
/* line: 49, address: 0x1803a6f68 */   **(_QWORD **)(v1 + 184) = v0;
/* line: 50, address: 0x1803a6f79 */   sub_18020D3E0(*(_QWORD *)(qword_1827D3E98 + 184), v0);
/* line: 51, address: 0x1803a6f87 */   for ( i = 5; i <= 13; ++i )
/* line: 52 */   {
/* line: 53, address: 0x1803a6f95 */     for ( j = 5; j <= 13; ++j )
/* line: 54 */     {
/* line: 55, address: 0x1803a6fa0 */       v5 = qword_1827D3858;
/* line: 56, address: 0x1803a6fa7 */       if ( !*(_DWORD *)(qword_1827D3858 + 224) )
/* line: 57, address: 0x1803a6fb0 */         il2cpp_runtime_class_init(qword_1827D3858);
/* line: 58, address: 0x1803a6fcb */       v6 = (int)sub_18126DCB0(v5, v2, 0i64);
/* line: 59, address: 0x1803a6fdc */       v9 = (int)sub_18126DCB0(v8, v7, 0i64);
/* line: 60, address: 0x1803a6feb */       v10 = (float)v6;
/* line: 61, address: 0x1803a6ff2 */       v11 = (float)v9;
/* line: 62, address: 0x1803a6ff7 */       if ( v6 <= v9 )
/* line: 63, address: 0x1803a7003 */         v12 = v11 / v10;
/* line: 64 */       else
/* line: 65, address: 0x1803a6ff9 */         v12 = v10 / v11;
/* line: 66, address: 0x1803a700d */       if ( !*(_DWORD *)(qword_1827D3858 + 224) )
/* line: 67, address: 0x1803a7016 */         il2cpp_runtime_class_init(qword_1827D3858);
/* line: 68, address: 0x1803a7022 */       v13 = sub_18126DBD0((unsigned int)v6, (unsigned int)v9, 0i64);
/* line: 69, address: 0x1803a7027 */       v15 = qword_1827D3E98;
/* line: 70, address: 0x1803a702e */       v16 = v13;
/* line: 71, address: 0x1803a7030 */       if ( !*(_DWORD *)(qword_1827D3E98 + 224) )
/* line: 72 */       {
/* line: 73, address: 0x1803a7039 */         il2cpp_runtime_class_init(qword_1827D3E98);
/* line: 74, address: 0x1803a703e */         v15 = qword_1827D3E98;
/* line: 75 */       }
/* line: 76, address: 0x1803a704c */       *((float *)&v23 + 3) = v12;
/* line: 77, address: 0x1803a7052 */       *(_QWORD *)&v23 = __PAIR64__(v9, v6);
/* line: 78, address: 0x1803a705a */       v17 = **(_QWORD **)(v15 + 184);
/* line: 79, address: 0x1803a7065 */       if ( !v17 )
/* line: 80, address: 0x1803a7065 */         goto LABEL_29;
/* line: 81, address: 0x1803a707c */       v25 = v16;
/* line: 82, address: 0x1803a705d */       DWORD2(v23) = v6 * v9;
/* line: 83, address: 0x1803a7080 */       v24 = v23;
/* line: 84, address: 0x1803a7085 */       sub_18000A8F0(v17, &v24, qword_1827D5378);
/* line: 85 */     }
/* line: 86 */   }
/* line: 87, address: 0x1803a70a2 */   v18 = qword_1827D3E98;
/* line: 88, address: 0x1803a70a9 */   if ( !*(_DWORD *)(qword_1827D3E98 + 224) )
/* line: 89 */   {
/* line: 90, address: 0x1803a70b5 */     il2cpp_runtime_class_init(qword_1827D3E98);
/* line: 91, address: 0x1803a70ba */     v18 = qword_1827D3E98;
/* line: 92 */   }
/* line: 93, address: 0x1803a70c1 */   v17 = qword_1827D9508;
/* line: 94, address: 0x1803a70d6 */   v19 = **(_QWORD **)(v18 + 184);
/* line: 95, address: 0x1803a70cf */   if ( !*(_DWORD *)(qword_1827D9508 + 224) )
/* line: 96 */   {
/* line: 97, address: 0x1803a70db */     il2cpp_runtime_class_init(qword_1827D9508);
/* line: 98, address: 0x1803a70e0 */     v17 = qword_1827D9508;
/* line: 99 */   }
/* line: 100, address: 0x1803a70ee */   v20 = *(_QWORD *)(*(_QWORD *)(v17 + 184) + 8i64);
/* line: 101, address: 0x1803a70f5 */   if ( !v20 )
/* line: 102 */   {
/* line: 103, address: 0x1803a70f7 */     if ( !*(_DWORD *)(v17 + 224) )
/* line: 104 */     {
/* line: 105, address: 0x1803a70ff */       il2cpp_runtime_class_init(v17);
/* line: 106, address: 0x1803a7104 */       v17 = qword_1827D9508;
/* line: 107 */     }
/* line: 108, address: 0x1803a7119 */     v21 = **(_QWORD **)(v17 + 184);
/* line: 109, address: 0x1803a7131 */     v20 = sub_18020E210(qword_1827EC368);
/* line: 110, address: 0x1803a7134 */     sub_18093AF70(v20, v21, qword_1827E79D0, 0i64);
/* line: 111, address: 0x1803a714a */     *(_QWORD *)(*(_QWORD *)(qword_1827D9508 + 184) + 8i64) = v20;
/* line: 112, address: 0x1803a7160 */     sub_18020D3E0(*(_QWORD *)(qword_1827D9508 + 184) + 8i64, v20);
/* line: 113 */   }
/* line: 114, address: 0x1803a7168 */   if ( !v19 )
/* line: 115 */ LABEL_29:
/* line: 116, address: 0x1803a71a7 */     sub_18020E270(v17, v2, v14);
/* line: 117, address: 0x1803a7177 */   return sub_180D619A0(v19, v20, qword_1827D54B8);
/* line: 118 */ }