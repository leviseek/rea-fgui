
longlong FUN_1803a8020(longlong param_1,longlong param_2)

{
  int iVar1;
  uint uVar2;
  undefined4 uVar3;
  longlong lVar4;
  bool bVar5;
  char cVar6;
  int iVar7;
  undefined4 uVar8;
  int iVar9;
  undefined8 uVar10;
  longlong lVar11;
  longlong lVar12;
  undefined8 uVar13;
  uint uVar14;
  undefined8 local_f0;
  undefined8 *puStack_e8;
  longlong local_e0;
  undefined8 local_d8;
  undefined8 *puStack_d0;
  longlong local_c8;
  longlong local_c0;
  longlong local_b8;
  undefined8 local_b0;
  undefined8 *local_a8;
  undefined8 local_a0;
  undefined8 *puStack_98;
  longlong local_90;
  longlong local_88;
  undefined8 local_80;
  undefined8 *puStack_78;
  longlong local_70;
  
  local_c0 = param_1;
  if (DAT_18297ccd7 == '\0') {
    thunk_FUN_1802243f0(&DAT_1827eba08);
    thunk_FUN_1802243f0(&DAT_1827eb8c8);
    thunk_FUN_1802243f0(&DAT_1827fa298);
    thunk_FUN_1802243f0(&DAT_1827f9938);
    thunk_FUN_1802243f0(&DAT_1827fa338);
    thunk_FUN_1802243f0(&DAT_1827f99d8);
    thunk_FUN_1802243f0(&DAT_1827f9a78);
    thunk_FUN_1802243f0(&DAT_1827fa3d8);
    thunk_FUN_1802243f0(&DAT_182813248);
    thunk_FUN_1802243f0(&DAT_1828132e0);
    thunk_FUN_1802243f0(&DAT_182810ce0);
    thunk_FUN_1802243f0(&DAT_182810e98);
    thunk_FUN_1802243f0(&DAT_182813370);
    thunk_FUN_1802243f0(&DAT_1828131b8);
    thunk_FUN_1802243f0(&DAT_182810f28);
    thunk_FUN_1802243f0(&DAT_1828257e8);
    thunk_FUN_1802243f0(&DAT_1827d3858);
    thunk_FUN_1802243f0(&DAT_182807900);
    thunk_FUN_1802243f0(&DAT_182807868);
    thunk_FUN_1802243f0(&DAT_182807998);
    thunk_FUN_1802243f0(&DAT_1827d3e98);
    DAT_18297ccd7 = '\x01';
  }
  local_a0 = 0;
  puStack_98 = (undefined8 *)0x0;
  local_90 = 0;
  lVar11 = *(longlong *)(param_1 + 0x18);
  if (lVar11 != 0) {
    if (*(char *)(lVar11 + 0x2d) != '\0') {
      if (*(char *)(lVar11 + 0x18) == '\0') {
        uVar10 = thunk_FUN_1802b3490(DAT_1827eb8c8);
        uVar13 = DAT_182807900;
      }
      else {
        uVar10 = thunk_FUN_1802b3490(DAT_1827eb8c8);
        uVar13 = DAT_182807868;
      }
      FUN_18093a5a0(uVar10,param_1,uVar13,0);
      if (param_2 == 0) goto LAB_1803a893b;
      FUN_180cf5940(param_2,uVar10,DAT_182810e98);
    }
    if (*(longlong *)(param_1 + 0x18) != 0) {
      iVar1 = *(int *)(*(longlong *)(param_1 + 0x18) + 0x14);
      bVar5 = false;
      if (param_2 != 0) {
        FUN_180c97960(&local_d8,param_2,DAT_182810ce0);
        local_f0 = local_d8;
        puStack_e8 = puStack_d0;
        local_e0 = local_c8;
        while (cVar6 = FUN_180a70c90(&local_f0,DAT_1827f99d8), cVar6 != '\0') {
          if (local_e0 == 0) {
                    /* WARNING: Subroutine does not return */
            FUN_18020e270();
          }
          if (*(char *)(local_e0 + 0x34) != '\0') {
            bVar5 = true;
          }
          if (*(longlong *)(param_1 + 0x18) == 0) {
                    /* WARNING: Subroutine does not return */
            FUN_18020e270();
          }
          if ((iVar1 < *(int *)(*(longlong *)(param_1 + 0x18) + 0x24) - *(int *)(local_e0 + 0x18))
             || (*(char *)(local_e0 + 0x34) != '\0')) {
            *(int *)(local_e0 + 0x18) = *(int *)(local_e0 + 0x18) + iVar1;
          }
          if (*(longlong *)(param_1 + 0x18) == 0) {
                    /* WARNING: Subroutine does not return */
            FUN_18020e270();
          }
          if (local_e0 == 0) {
                    /* WARNING: Subroutine does not return */
            FUN_18020e270();
          }
          if ((iVar1 < *(int *)(*(longlong *)(param_1 + 0x18) + 0x28) - *(int *)(local_e0 + 0x1c))
             || (*(char *)(local_e0 + 0x34) != '\0')) {
            *(int *)(local_e0 + 0x1c) = *(int *)(local_e0 + 0x1c) + iVar1;
          }
        }
        FUN_180304f90(&local_f0,DAT_1827f9938);
        lVar11 = thunk_FUN_1802b3490(DAT_1828257e8);
        FUN_180b7c7a0(lVar11,DAT_1828131b8);
        local_b8 = lVar11;
        do {
          if (*(int *)(param_2 + 0x18) < 1) {
            uVar13 = thunk_FUN_1802b3490(DAT_1827eba08);
            FUN_18093a5a0(uVar13,param_1,DAT_182807998,0);
            if (lVar11 != 0) {
              FUN_180cf5940(lVar11,uVar13,DAT_182813370);
              FUN_180c97960(&local_d8,lVar11,DAT_1828132e0);
              local_a0 = local_d8;
              puStack_98 = puStack_d0;
              local_90 = local_c8;
              while( true ) {
                cVar6 = FUN_180a70c90(&local_a0,DAT_1827fa338);
                lVar11 = local_90;
                if (cVar6 == '\0') {
                  FUN_180304f90(&local_a0,DAT_1827fa298);
                  return local_b8;
                }
                local_88 = local_90;
                if (local_90 == 0) {
                    /* WARNING: Subroutine does not return */
                  FUN_18020e270();
                }
                if (*(longlong *)(local_90 + 0x10) == 0) {
                    /* WARNING: Subroutine does not return */
                  FUN_18020e270();
                }
                FUN_180c97960(&local_80,*(longlong *)(local_90 + 0x10),DAT_182810ce0);
                local_f0 = local_80;
                puStack_e8 = puStack_78;
                local_e0 = local_70;
                local_b0 = 0;
                local_a8 = &local_f0;
                while (cVar6 = FUN_180a70c90(&local_f0,DAT_1827f99d8), lVar12 = local_e0,
                      cVar6 != '\0') {
                  if (local_e0 == 0) {
                    /* WARNING: Subroutine does not return */
                    FUN_18020e270();
                  }
                  lVar4 = *(longlong *)(local_c0 + 0x18);
                  if (*(char *)(local_e0 + 0x20) == '\0') {
                    if (lVar4 == 0) {
                    /* WARNING: Subroutine does not return */
                      FUN_18020e270();
                    }
                    if ((iVar1 < *(int *)(lVar4 + 0x24) - *(int *)(local_e0 + 0x18)) ||
                       (*(char *)(local_e0 + 0x34) != '\0')) {
                      *(int *)(local_e0 + 0x18) = *(int *)(local_e0 + 0x18) - iVar1;
                    }
                    if (*(longlong *)(param_1 + 0x18) == 0) {
                    /* WARNING: Subroutine does not return */
                      FUN_18020e270();
                    }
                    iVar7 = *(int *)(*(longlong *)(param_1 + 0x18) + 0x28);
                    if (local_e0 == 0) {
                    /* WARNING: Subroutine does not return */
                      FUN_18020e270();
                    }
                  }
                  else {
                    if (lVar4 == 0) {
                    /* WARNING: Subroutine does not return */
                      FUN_18020e270();
                    }
                    if ((iVar1 < *(int *)(lVar4 + 0x28) - *(int *)(local_e0 + 0x18)) ||
                       (*(char *)(local_e0 + 0x34) != '\0')) {
                      *(int *)(local_e0 + 0x18) = *(int *)(local_e0 + 0x18) - iVar1;
                    }
                    if (*(longlong *)(param_1 + 0x18) == 0) {
                    /* WARNING: Subroutine does not return */
                      FUN_18020e270();
                    }
                    iVar7 = *(int *)(*(longlong *)(param_1 + 0x18) + 0x24);
                    if (local_e0 == 0) {
                    /* WARNING: Subroutine does not return */
                      FUN_18020e270();
                    }
                  }
                  if ((iVar1 < iVar7 - *(int *)(local_e0 + 0x1c)) ||
                     (*(char *)(local_e0 + 0x34) != '\0')) {
                    *(int *)(local_e0 + 0x1c) = *(int *)(local_e0 + 0x1c) - iVar1;
                  }
                  if (bVar5) {
                    if (lVar11 == 0) {
                    /* WARNING: Subroutine does not return */
                      FUN_18020e270();
                    }
                    if (*(int *)(local_e0 + 0x18) != *(int *)(lVar11 + 0x24)) {
                      iVar7 = *(int *)(local_e0 + 0x10);
                      iVar9 = FUN_18035b7f0((float)iVar1 * 0.5,0);
                      *(int *)(lVar12 + 0x10) = iVar9 + iVar7;
                    }
                    if (*(int *)(lVar12 + 0x1c) != *(int *)(lVar11 + 0x28)) {
                      iVar7 = *(int *)(lVar12 + 0x14);
                      iVar9 = FUN_18035b7f0((float)iVar1 * 0.5,0);
                      *(int *)(lVar12 + 0x14) = iVar9 + iVar7;
                    }
                  }
                }
                FUN_180304f90(&local_f0,DAT_1827f9938);
                if (lVar11 == 0) {
                    /* WARNING: Subroutine does not return */
                  FUN_18020e270();
                }
                if (*(longlong *)(lVar11 + 0x18) == 0) break;
                FUN_180c97960(&local_80,*(longlong *)(lVar11 + 0x18),DAT_182810ce0);
                local_f0 = local_80;
                puStack_e8 = puStack_78;
                local_e0 = local_70;
                local_d8 = 0;
                puStack_d0 = &local_f0;
                while (cVar6 = FUN_180a70c90(&local_f0,DAT_1827f99d8), cVar6 != '\0') {
                  if (local_e0 == 0) {
                    /* WARNING: Subroutine does not return */
                    FUN_18020e270();
                  }
                  lVar11 = *(longlong *)(local_c0 + 0x18);
                  if (*(char *)(local_e0 + 0x20) == '\0') {
                    if (lVar11 == 0) {
                    /* WARNING: Subroutine does not return */
                      FUN_18020e270();
                    }
                    if ((iVar1 < *(int *)(lVar11 + 0x24) - *(int *)(local_e0 + 0x18)) ||
                       (*(char *)(local_e0 + 0x34) != '\0')) {
                      *(int *)(local_e0 + 0x18) = *(int *)(local_e0 + 0x18) - iVar1;
                    }
                    if (*(longlong *)(param_1 + 0x18) == 0) {
                    /* WARNING: Subroutine does not return */
                      FUN_18020e270();
                    }
                    iVar7 = *(int *)(*(longlong *)(param_1 + 0x18) + 0x28);
                    if (local_e0 == 0) {
                    /* WARNING: Subroutine does not return */
                      FUN_18020e270();
                    }
                  }
                  else {
                    if (lVar11 == 0) {
                    /* WARNING: Subroutine does not return */
                      FUN_18020e270();
                    }
                    if ((iVar1 < *(int *)(lVar11 + 0x28) - *(int *)(local_e0 + 0x18)) ||
                       (*(char *)(local_e0 + 0x34) != '\0')) {
                      *(int *)(local_e0 + 0x18) = *(int *)(local_e0 + 0x18) - iVar1;
                    }
                    if (*(longlong *)(param_1 + 0x18) == 0) {
                    /* WARNING: Subroutine does not return */
                      FUN_18020e270();
                    }
                    iVar7 = *(int *)(*(longlong *)(param_1 + 0x18) + 0x24);
                    if (local_e0 == 0) {
                    /* WARNING: Subroutine does not return */
                      FUN_18020e270();
                    }
                  }
                  if ((iVar1 < iVar7 - *(int *)(local_e0 + 0x1c)) ||
                     (*(char *)(local_e0 + 0x34) != '\0')) {
                    *(int *)(local_e0 + 0x1c) = *(int *)(local_e0 + 0x1c) - iVar1;
                  }
                }
                FUN_180304f90(&local_f0,DAT_1827f9938);
              }
                    /* WARNING: Subroutine does not return */
              FUN_18020e270();
            }
            break;
          }
          lVar12 = FUN_1803a75e0(param_1,param_2,0);
          if (lVar12 == 0) {
            return 0;
          }
          lVar4 = *(longlong *)(param_1 + 0x18);
          if (lVar4 == 0) break;
          if (*(char *)(lVar4 + 0x10) == '\0') {
            if (*(char *)(lVar4 + 0x11) != '\0') {
              iVar7 = FUN_18035b790((float)*(int *)(lVar12 + 0x24) * 0.25,0);
              *(int *)(lVar12 + 0x24) = iVar7 * 4;
              iVar7 = FUN_18035b790((float)*(int *)(lVar12 + 0x28) * 0.25,0);
              *(int *)(lVar12 + 0x28) = iVar7 * 4;
            }
          }
          else {
            uVar2 = *(uint *)(lVar12 + 0x24);
            if (*(int *)(DAT_1827d3e98 + 0xe0) == 0) {
              il2cpp_runtime_class_init();
            }
            if ((((int)uVar2 < 1) || (uVar14 = uVar2, (uVar2 & uVar2 - 1) != 0)) &&
               (uVar14 = 1, 1 < (int)uVar2)) {
              do {
                uVar14 = uVar14 * 2;
              } while ((int)uVar14 < (int)uVar2);
            }
            *(uint *)(lVar12 + 0x24) = uVar14;
            uVar2 = *(uint *)(lVar12 + 0x28);
            if ((((int)uVar2 < 1) || (uVar14 = uVar2, (uVar2 & uVar2 - 1) != 0)) &&
               (uVar14 = 1, 1 < (int)uVar2)) {
              do {
                uVar14 = uVar14 * 2;
              } while ((int)uVar14 < (int)uVar2);
            }
            *(uint *)(lVar12 + 0x28) = uVar14;
          }
          if (*(longlong *)(param_1 + 0x18) == 0) break;
          if (*(char *)(*(longlong *)(param_1 + 0x18) + 0x2c) != '\0') {
            uVar8 = *(undefined4 *)(lVar12 + 0x24);
            uVar3 = *(undefined4 *)(lVar12 + 0x28);
            if (*(int *)(DAT_1827d3858 + 0xe0) == 0) {
              il2cpp_runtime_class_init();
            }
            uVar8 = FUN_18126dbd0(uVar8,uVar3,0);
            *(undefined4 *)(lVar12 + 0x28) = uVar8;
            *(undefined4 *)(lVar12 + 0x24) = uVar8;
          }
          if (lVar11 == 0) break;
          FUN_180002f30(lVar11,lVar12);
          param_2 = *(longlong *)(lVar12 + 0x18);
        } while (param_2 != 0);
      }
    }
  }
LAB_1803a893b:
                    /* WARNING: Subroutine does not return */
  FUN_18020e270();
}

