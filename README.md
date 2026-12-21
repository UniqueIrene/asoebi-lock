# AsoEbi Lock
Guests pay for aso-ebi fabric into a Soroban contract, not to a person.
The vendor is paid only by entering the guest's secret pickup code.
If the fabric isn't collected by the deadline, the guest can claim a refund.

## Testnet
Contract: CAG5PDNYII3DCCAILQKU2RLD5TA6HKM7STOVCCRKERA26VJOZQ32HGBD
Pay tx: 6bb3d03145e1eb355813cb2de679cd7b7fc7030966197d70cd81e40245c21451
Collect tx: 72ef1a3b71a44fc3cf92e261486ae09a450f7bbd795e8008fabc167b7e3251ad

## Run
stellar contract build
stellar contract deploy --wasm target/wasm32v1-none/release/hello_world.wasm --source-account host --network testnet

## Live demo
https://uniqueirene.github.io/asoebi-lock/