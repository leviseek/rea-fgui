
longlong FUN_1803a71b0(longlong param_1,char param_2,undefined4 param_3,undefined4 param_4,
                      longlong param_5)

{
  undefined1 uVar1;
  int iVar2;
  int iVar3;
  undefined4 uVar4;
  uint uVar5;
  longlong lVar6;
  longlong lVar7;
  longlong lVar8;
  longlong lVar9;
  undefined8 uVar10;
  longlong lVar11;
  int iVar12;
  uint uVar13;
  longlong local_50;
  
  if (DAT_18297ccd9 == '\0') {
    thunk_FUN_1802243f0(&DAT_182810bb8);
    thunk_FUN_1802243f0(&DAT_182810b20);
    thunk_FUN_1802243f0(&DAT_182810f28);
    thunk_FUN_1802243f0(&DAT_182810fb8);
    thunk_FUN_1802243f0(&DAT_182825220);
    thunk_FUN_1802243f0(&DAT_1827d3df8);
    DAT_18297ccd9 = '\x01';
  }
  local_50 = 0;
  if (*(int *)(DAT_1827d3df8 + 0xe0) == 0) {
    il2cpp_runtime_class_init(DAT_1827d3df8);
  }
  lVar6 = **(longlong **)(DAT_1827d3df8 + 0xb8);
  if ((lVar6 != 0) && (param_5 != 0)) {
    iVar2 = *(int *)(lVar6 + 0x18);
    uVar13 = 0;
    iVar3 = *(int *)(param_5 + 0x18);
    lVar11 = 0;
    if (0 < iVar2) {
      do {
        if (*(uint *)(lVar6 + 0x18) <= uVar13) {
LAB_1803a75cb:
                    /* WARNING: Subroutine does not return */
          FUN_18020e260();
        }
        uVar4 = *(undefined4 *)(lVar6 + 0x20 + (longlong)(int)uVar13 * 4);
        if (*(longlong *)(param_1 + 0x18) == 0) goto LAB_1803a75c5;
        lVar11 = *(longlong *)(param_1 + 0x10);
        uVar1 = *(undefined1 *)(*(longlong *)(param_1 + 0x18) + 0x18);
        if (lVar11 == 0) goto LAB_1803a75c5;
        if (DAT_18297ccc5 == '\0') {
          thunk_FUN_1802243f0(&DAT_182810bb8);
          thunk_FUN_1802243f0(&DAT_182810c48);
          thunk_FUN_1802243f0(&DAT_1827dec48);
          DAT_18297ccc5 = '\x01';
        }
        *(undefined4 *)(lVar11 + 0x10) = param_3;
        *(undefined4 *)(lVar11 + 0x14) = param_4;
        *(undefined1 *)(lVar11 + 0x18) = uVar1;
        lVar8 = thunk_FUN_1802b3490(DAT_1827dec48);
        FUN_180304f90(lVar8);
        *(undefined4 *)(lVar8 + 0x28) = 0xffffffff;
        *(undefined4 *)(lVar8 + 0x18) = param_3;
        *(undefined4 *)(lVar8 + 0x1c) = param_4;
        *(undefined8 *)(lVar8 + 0x10) = 0;
        lVar9 = *(longlong *)(lVar11 + 0x20);
        if (lVar9 == 0) goto LAB_1803a75c5;
        iVar12 = *(int *)(lVar9 + 0x18);
        *(int *)(lVar9 + 0x1c) = *(int *)(lVar9 + 0x1c) + 1;
        *(undefined4 *)(lVar9 + 0x18) = 0;
        if (0 < iVar12) {
          FUN_181280870(*(undefined8 *)(lVar9 + 0x10),0,iVar12,0);
        }
        lVar9 = *(longlong *)(lVar11 + 0x28);
        if (lVar9 == 0) goto LAB_1803a75c5;
        iVar12 = *(int *)(lVar9 + 0x18);
        *(int *)(lVar9 + 0x1c) = *(int *)(lVar9 + 0x1c) + 1;
        *(undefined4 *)(lVar9 + 0x18) = 0;
        if (0 < iVar12) {
          FUN_181280870(*(undefined8 *)(lVar9 + 0x10),0,iVar12,0);
        }
        lVar9 = DAT_182810bb8;
        lVar11 = *(longlong *)(lVar11 + 0x28);
        if (lVar11 == 0) goto LAB_1803a75c5;
        *(int *)(lVar11 + 0x1c) = *(int *)(lVar11 + 0x1c) + 1;
        lVar7 = *(longlong *)(lVar11 + 0x10);
        uVar5 = *(uint *)(lVar11 + 0x18);
        if (lVar7 == 0) goto LAB_1803a75c5;
        if (uVar5 < *(uint *)(lVar7 + 0x18)) {
          *(uint *)(lVar11 + 0x18) = uVar5 + 1;
          if (*(uint *)(lVar7 + 0x18) <= uVar5) goto LAB_1803a75cb;
          *(longlong *)(lVar7 + 0x20 + (longlong)(int)uVar5 * 8) = lVar8;
          FUN_18020d3e0(lVar7 + 0x20 + (longlong)(int)uVar5 * 8,lVar8);
        }
        else {
          FUN_180ced120(lVar11,lVar8,
                        *(undefined8 *)(*(longlong *)(*(longlong *)(lVar9 + 0x20) + 0xc0) + 0x70));
        }
        if (*(longlong *)(param_1 + 0x18) == 0) goto LAB_1803a75c5;
        if (*(char *)(*(longlong *)(param_1 + 0x18) + 0x2d) == '\0') {
          if (*(uint *)(lVar6 + 0x18) <= uVar13) goto LAB_1803a75cb;
          if (*(longlong *)(param_1 + 0x10) == 0) goto LAB_1803a75c5;
          lVar11 = FUN_1803a9e50(*(longlong *)(param_1 + 0x10),param_5,
                                 *(undefined4 *)(lVar6 + 0x20 + (longlong)(int)uVar13 * 4));
        }
        else {
          lVar9 = thunk_FUN_1802b3490(DAT_182825220);
          FUN_180b7c7a0(lVar9,DAT_182810b20);
          iVar12 = 0;
          if (0 < iVar3) {
            do {
              lVar11 = *(longlong *)(param_1 + 0x10);
              uVar10 = FUN_180ca5080(param_5,iVar12,DAT_182810fb8);
              if (lVar11 == 0) goto LAB_1803a75c5;
              lVar11 = FUN_1803a9c00(lVar11,uVar10,uVar4);
              if (lVar11 == 0) {
                while (iVar12 < iVar3) {
                  uVar10 = FUN_180ca5080(param_5,iVar12,DAT_182810fb8);
                  if (lVar9 == 0) goto LAB_1803a75c5;
                  FUN_180002f30(lVar9,uVar10,DAT_182810bb8);
                  iVar12 = iVar12 + 1;
                }
              }
              iVar12 = iVar12 + 1;
            } while (iVar12 < iVar3);
          }
          if ((*(longlong *)(param_1 + 0x10) == 0) ||
             (lVar11 = FUN_1803a97e0(*(longlong *)(param_1 + 0x10),0), lVar11 == 0))
          goto LAB_1803a75c5;
          *(longlong *)(lVar11 + 0x18) = lVar9;
          FUN_18020d3e0(lVar11 + 0x18);
        }
        lVar9 = local_50;
        if (param_2 == '\0') {
LAB_1803a755a:
          if ((lVar11 == 0) || (*(longlong *)(lVar11 + 0x10) == 0)) goto LAB_1803a75c5;
          if ((*(int *)(*(longlong *)(lVar11 + 0x10) + 0x18) != 0) &&
             ((lVar9 = lVar11, local_50 != 0 &&
              (*(float *)(lVar11 + 0x20) <= *(float *)(local_50 + 0x20) &&
               *(float *)(local_50 + 0x20) != *(float *)(lVar11 + 0x20))))) {
            lVar9 = local_50;
          }
        }
        else {
          if ((lVar11 == 0) || (*(longlong *)(lVar11 + 0x18) == 0)) goto LAB_1803a75c5;
          if (*(int *)(*(longlong *)(lVar11 + 0x18) + 0x18) < 1) goto LAB_1803a755a;
        }
        local_50 = lVar9;
        uVar13 = uVar13 + 1;
        lVar11 = local_50;
      } while ((int)uVar13 < iVar2);
    }
    return lVar11;
  }
LAB_1803a75c5:
                    /* WARNING: Subroutine does not return */
  FUN_18020e270();
}

