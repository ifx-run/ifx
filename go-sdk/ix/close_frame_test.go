package ix

import (
	"testing"

	"github.com/gagliardetto/solana-go"
	"github.com/ifx-run/ifx/go-sdk/constants"
)

func TestBuildCloseFrameAccountOrder(t *testing.T) {
	frame := solana.NewWallet().PublicKey()
	authority := solana.NewWallet().PublicKey()
	destination := solana.NewWallet().PublicKey()

	built := BuildCloseFrame(frame, authority, destination, nil)
	metas := built.Accounts()
	if len(metas) != 3 {
		t.Fatalf("account count %d", len(metas))
	}
	if !metas[0].PublicKey.Equals(authority) || !metas[0].IsSigner || metas[0].IsWritable {
		t.Fatalf("authority meta %+v", metas[0])
	}
	if !metas[1].PublicKey.Equals(frame) || metas[1].IsSigner || !metas[1].IsWritable {
		t.Fatalf("frame meta %+v", metas[1])
	}
	if !metas[2].PublicKey.Equals(destination) || metas[2].IsSigner || !metas[2].IsWritable {
		t.Fatalf("destination meta %+v", metas[2])
	}
	data, err := built.Data()
	if err != nil {
		t.Fatal(err)
	}
	if len(data) != 1 || data[0] != constants.IxDiscCloseFrame {
		t.Fatalf("data %v", data)
	}
}
