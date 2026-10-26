
longlong FUN_1803aa3a0(longlong param_1,longlong param_2,int param_3)

{
  char cVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  longlong lVar6;
  longlong lVar7;
  int iVar8;
  
  if (param_2 != 0) {
    iVar2 = *(int *)(param_2 + 0x18);
    iVar3 = *(int *)(param_2 + 0x1c);
    if (*(longlong *)(param_1 + 0x30) == 0) goto LAB_1803aa727;
    iVar8 = 0;
    *(undefined4 *)(*(longlong *)(param_1 + 0x30) + 0x1c) = 0;
    if (param_3 == 0) {
      lVar7 = FUN_1803a91e0(param_1,iVar2,iVar3,*(char *)(param_2 + 0x35) == '\0',0);
    }
    else if (param_3 == 1) {
      lVar7 = FUN_1803a8fb0(param_1,iVar2,iVar3,*(char *)(param_2 + 0x35) == '\0',0);
    }
    else {
      if (param_3 != 2) {
        if (param_3 != 3) {
          if (param_3 == 4) {
            cVar1 = *(char *)(param_2 + 0x35);
            if (DAT_18297ccd2 == '\0') {
              thunk_FUN_1802243f0(&DAT_182810f28);
              thunk_FUN_1802243f0(&DAT_182810fb8);
              DAT_18297ccd2 = '\x01';
            }
            lVar7 = *(longlong *)(param_1 + 0x30);
            if (lVar7 != 0) {
              *(undefined4 *)(lVar7 + 0x2c) = 0xffffffff;
              *(undefined4 *)(lVar7 + 0x30) = 0;
              if (*(longlong *)(param_1 + 0x28) != 0) {
                iVar4 = *(int *)(*(longlong *)(param_1 + 0x28) + 0x18);
                if (0 < iVar4) {
                  do {
                    if ((*(longlong *)(param_1 + 0x28) == 0) ||
                       (lVar6 = FUN_180ca5080(*(longlong *)(param_1 + 0x28),iVar8,DAT_182810fb8),
                       lVar6 == 0)) goto LAB_1803aa727;
                    if ((iVar2 <= *(int *)(lVar6 + 0x18)) && (iVar3 <= *(int *)(lVar6 + 0x1c))) {
                      iVar5 = FUN_1803a8c30(param_1,*(undefined4 *)(lVar6 + 0x10),
                                            *(undefined4 *)(lVar6 + 0x14),iVar2,iVar3,0);
                      if (*(int *)(lVar7 + 0x2c) < iVar5) {
                        *(undefined4 *)(lVar7 + 0x10) = *(undefined4 *)(lVar6 + 0x10);
                        *(undefined4 *)(lVar7 + 0x14) = *(undefined4 *)(lVar6 + 0x14);
                        *(int *)(lVar7 + 0x18) = iVar2;
                        *(int *)(lVar7 + 0x1c) = iVar3;
                        *(int *)(lVar7 + 0x2c) = iVar5;
                        *(undefined1 *)(lVar7 + 0x20) = 0;
                      }
                    }
                    if ((((*(byte *)(param_1 + 0x18) & cVar1 == '\0') != 0) &&
                        (iVar3 <= *(int *)(lVar6 + 0x18))) && (iVar2 <= *(int *)(lVar6 + 0x1c))) {
                      iVar5 = FUN_1803a8c30(param_1,*(undefined4 *)(lVar6 + 0x10),
                                            *(undefined4 *)(lVar6 + 0x14),iVar3,iVar2,0);
                      if (*(int *)(lVar7 + 0x2c) < iVar5) {
                        *(undefined4 *)(lVar7 + 0x10) = *(undefined4 *)(lVar6 + 0x10);
                        *(undefined4 *)(lVar7 + 0x14) = *(undefined4 *)(lVar6 + 0x14);
                        *(int *)(lVar7 + 0x18) = iVar3;
                        *(int *)(lVar7 + 0x1c) = iVar2;
                        *(int *)(lVar7 + 0x2c) = iVar5;
                        *(undefined1 *)(lVar7 + 0x20) = 1;
                      }
                    }
                    iVar8 = iVar8 + 1;
                  } while (iVar8 < iVar4);
                }
                *(int *)(lVar7 + 0x2c) = -*(int *)(lVar7 + 0x2c);
                goto LAB_1803aa6d4;
              }
            }
          }
          goto LAB_1803aa727;
        }
        cVar1 = *(char *)(param_2 + 0x35);
        if (DAT_18297cccc == '\0') {
          thunk_FUN_1802243f0(&DAT_182810f28);
          thunk_FUN_1802243f0(&DAT_182810fb8);
          DAT_18297cccc = '\x01';
        }
        lVar7 = *(longlong *)(param_1 + 0x30);
        if (lVar7 == 0) goto LAB_1803aa727;
        *(undefined4 *)(lVar7 + 0x2c) = 0x7fffffff;
        if (*(longlong *)(param_1 + 0x28) == 0) goto LAB_1803aa727;
        iVar4 = *(int *)(*(longlong *)(param_1 + 0x28) + 0x18);
        if (0 < iVar4) {
          do {
            if ((*(longlong *)(param_1 + 0x28) == 0) ||
               (lVar6 = FUN_180ca5080(*(longlong *)(param_1 + 0x28),iVar8,DAT_182810fb8), lVar6 == 0
               )) goto LAB_1803aa727;
            if ((iVar2 <= *(int *)(lVar6 + 0x18)) && (iVar3 <= *(int *)(lVar6 + 0x1c))) {
              iVar5 = *(int *)(lVar6 + 0x14) + iVar3;
              if ((iVar5 < *(int *)(lVar7 + 0x2c)) ||
                 ((iVar5 == *(int *)(lVar7 + 0x2c) &&
                  (*(int *)(lVar6 + 0x10) < *(int *)(lVar7 + 0x30))))) {
                *(undefined4 *)(lVar7 + 0x10) = *(undefined4 *)(lVar6 + 0x10);
                *(undefined4 *)(lVar7 + 0x14) = *(undefined4 *)(lVar6 + 0x14);
                *(int *)(lVar7 + 0x18) = iVar2;
                *(int *)(lVar7 + 0x1c) = iVar3;
                *(int *)(lVar7 + 0x2c) = iVar5;
                *(undefined4 *)(lVar7 + 0x30) = *(undefined4 *)(lVar6 + 0x10);
                *(undefined1 *)(lVar7 + 0x20) = 0;
              }
            }
            if ((((*(byte *)(param_1 + 0x18) & cVar1 == '\0') != 0) &&
                (iVar3 <= *(int *)(lVar6 + 0x18))) && (iVar2 <= *(int *)(lVar6 + 0x1c))) {
              iVar5 = *(int *)(lVar6 + 0x14) + iVar2;
              if ((iVar5 < *(int *)(lVar7 + 0x2c)) ||
                 ((iVar5 == *(int *)(lVar7 + 0x2c) &&
                  (*(int *)(lVar6 + 0x10) < *(int *)(lVar7 + 0x30))))) {
                *(undefined4 *)(lVar7 + 0x10) = *(undefined4 *)(lVar6 + 0x10);
                *(undefined4 *)(lVar7 + 0x14) = *(undefined4 *)(lVar6 + 0x14);
                *(int *)(lVar7 + 0x18) = iVar3;
                *(int *)(lVar7 + 0x1c) = iVar2;
                *(int *)(lVar7 + 0x2c) = iVar5;
                *(undefined4 *)(lVar7 + 0x30) = *(undefined4 *)(lVar6 + 0x10);
                *(undefined1 *)(lVar7 + 0x20) = 1;
              }
            }
            iVar8 = iVar8 + 1;
          } while (iVar8 < iVar4);
        }
        goto LAB_1803aa6d4;
      }
      lVar7 = FUN_1803a8db0(param_1,iVar2,iVar3,*(char *)(param_2 + 0x35) == '\0',0);
    }
    if (lVar7 != 0) {
LAB_1803aa6d4:
      if (*(int *)(lVar7 + 0x1c) == 0) {
        *(undefined4 *)(lVar7 + 0x2c) = 0x7fffffff;
        *(undefined4 *)(lVar7 + 0x30) = 0x7fffffff;
      }
      *(undefined4 *)(lVar7 + 0x24) = *(undefined4 *)(param_2 + 0x24);
      *(undefined4 *)(lVar7 + 0x28) = *(undefined4 *)(param_2 + 0x28);
      *(undefined1 *)(lVar7 + 0x34) = *(undefined1 *)(param_2 + 0x34);
      *(undefined1 *)(lVar7 + 0x35) = *(undefined1 *)(param_2 + 0x35);
      return lVar7;
    }
  }
LAB_1803aa727:
                    /* WARNING: Subroutine does not return */
  FUN_18020e270();
}

