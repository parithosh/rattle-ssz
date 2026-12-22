module

public import EthLib.Consensus.Containers.Block
public import EthLib.Consensus.Containers.State
public import EthLib.Consensus.Containers.Bid

/-!
EthLib's own description of each beacon block and state we ship, per fork and preset. EthLib reads them off its typed
containers (`SszType.desc`); refine/Beacon.antt proves our schemas give the same descriptions.
tools/gen-ethlib.sh translates this module with EthLib.
-/

@[expose] public section

namespace BeaconDescs

open EthLib.Consensus EthLib.Serialization.Ssz

def deneb_mainnet_block : Desc := SszType.desc (BeaconBlock Preset.mainnet .dencun)
def deneb_mainnet_signed_block : Desc := SszType.desc (SignedBeaconBlock Preset.mainnet .dencun)
def deneb_mainnet_state : Desc := SszType.desc (BeaconState Preset.mainnet .dencun)
def deneb_minimal_block : Desc := SszType.desc (BeaconBlock Preset.minimal .dencun)
def deneb_minimal_signed_block : Desc := SszType.desc (SignedBeaconBlock Preset.minimal .dencun)
def deneb_minimal_state : Desc := SszType.desc (BeaconState Preset.minimal .dencun)
def electra_mainnet_block : Desc := SszType.desc (BeaconBlock Preset.mainnet .pectra)
def electra_mainnet_signed_block : Desc := SszType.desc (SignedBeaconBlock Preset.mainnet .pectra)
def electra_mainnet_state : Desc := SszType.desc (BeaconState Preset.mainnet .pectra)
def electra_minimal_block : Desc := SszType.desc (BeaconBlock Preset.minimal .pectra)
def electra_minimal_signed_block : Desc := SszType.desc (SignedBeaconBlock Preset.minimal .pectra)
def electra_minimal_state : Desc := SszType.desc (BeaconState Preset.minimal .pectra)
def fulu_mainnet_block : Desc := SszType.desc (BeaconBlock Preset.mainnet .fusaka)
def fulu_mainnet_signed_block : Desc := SszType.desc (SignedBeaconBlock Preset.mainnet .fusaka)
def fulu_mainnet_state : Desc := SszType.desc (BeaconState Preset.mainnet .fusaka)
def fulu_minimal_block : Desc := SszType.desc (BeaconBlock Preset.minimal .fusaka)
def fulu_minimal_signed_block : Desc := SszType.desc (SignedBeaconBlock Preset.minimal .fusaka)
def fulu_minimal_state : Desc := SszType.desc (BeaconState Preset.minimal .fusaka)
def gloas_mainnet_block : Desc := SszType.desc (BeaconBlock Preset.mainnet .glamsterdam)
def gloas_mainnet_signed_block : Desc := SszType.desc (SignedBeaconBlock Preset.mainnet .glamsterdam)
def gloas_mainnet_state : Desc := SszType.desc (BeaconState Preset.mainnet .glamsterdam)
def gloas_minimal_block : Desc := SszType.desc (BeaconBlock Preset.minimal .glamsterdam)
def gloas_minimal_signed_block : Desc := SszType.desc (SignedBeaconBlock Preset.minimal .glamsterdam)
def gloas_minimal_state : Desc := SszType.desc (BeaconState Preset.minimal .glamsterdam)
def gloas_mainnet_envelope : Desc := SszType.desc (ExecutionPayloadEnvelope Preset.mainnet .glamsterdam)
def gloas_mainnet_signed_envelope : Desc := SszType.desc (SignedExecutionPayloadEnvelope Preset.mainnet .glamsterdam)
def gloas_minimal_envelope : Desc := SszType.desc (ExecutionPayloadEnvelope Preset.minimal .glamsterdam)
def gloas_minimal_signed_envelope : Desc := SszType.desc (SignedExecutionPayloadEnvelope Preset.minimal .glamsterdam)

end BeaconDescs
