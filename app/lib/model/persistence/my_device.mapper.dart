// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
// ignore_for_file: type=lint
// ignore_for_file: invalid_use_of_protected_member
// ignore_for_file: unused_element, unnecessary_cast, override_on_non_overriding_member
// ignore_for_file: strict_raw_type, inference_failure_on_untyped_parameter

part of 'my_device.dart';

class MyDeviceMapper extends ClassMapperBase<MyDevice> {
  MyDeviceMapper._();

  static MyDeviceMapper? _instance;
  static MyDeviceMapper ensureInitialized() {
    if (_instance == null) {
      MapperContainer.globals.use(_instance = MyDeviceMapper._());
    }
    return _instance!;
  }

  @override
  final String id = 'MyDevice';

  static String _$id(MyDevice v) => v.id;
  static const Field<MyDevice, String> _f$id = Field('id', _$id);
  static String _$name(MyDevice v) => v.name;
  static const Field<MyDevice, String> _f$name = Field('name', _$name);
  static String _$key(MyDevice v) => v.key;
  static const Field<MyDevice, String> _f$key = Field('key', _$key);
  static bool _$autoAccept(MyDevice v) => v.autoAccept;
  static const Field<MyDevice, bool> _f$autoAccept = Field(
    'autoAccept',
    _$autoAccept,
    opt: true,
    def: true,
  );

  @override
  final MappableFields<MyDevice> fields = const {
    #id: _f$id,
    #name: _f$name,
    #key: _f$key,
    #autoAccept: _f$autoAccept,
  };

  static MyDevice _instantiate(DecodingData data) {
    return MyDevice(
      id: data.dec(_f$id),
      name: data.dec(_f$name),
      key: data.dec(_f$key),
      autoAccept: data.dec(_f$autoAccept),
    );
  }

  @override
  final Function instantiate = _instantiate;

  static MyDevice fromJson(Map<String, dynamic> map) {
    return ensureInitialized().decodeMap<MyDevice>(map);
  }

  static MyDevice deserialize(String json) {
    return ensureInitialized().decodeJson<MyDevice>(json);
  }
}

mixin MyDeviceMappable {
  String serialize() {
    return MyDeviceMapper.ensureInitialized().encodeJson<MyDevice>(
      this as MyDevice,
    );
  }

  Map<String, dynamic> toJson() {
    return MyDeviceMapper.ensureInitialized().encodeMap<MyDevice>(
      this as MyDevice,
    );
  }

  MyDeviceCopyWith<MyDevice, MyDevice, MyDevice> get copyWith =>
      _MyDeviceCopyWithImpl<MyDevice, MyDevice>(
        this as MyDevice,
        $identity,
        $identity,
      );
  @override
  String toString() {
    return MyDeviceMapper.ensureInitialized().stringifyValue(this as MyDevice);
  }

  @override
  bool operator ==(Object other) {
    return MyDeviceMapper.ensureInitialized().equalsValue(
      this as MyDevice,
      other,
    );
  }

  @override
  int get hashCode {
    return MyDeviceMapper.ensureInitialized().hashValue(this as MyDevice);
  }
}

extension MyDeviceValueCopy<$R, $Out> on ObjectCopyWith<$R, MyDevice, $Out> {
  MyDeviceCopyWith<$R, MyDevice, $Out> get $asMyDevice =>
      $base.as((v, t, t2) => _MyDeviceCopyWithImpl<$R, $Out>(v, t, t2));
}

abstract class MyDeviceCopyWith<$R, $In extends MyDevice, $Out>
    implements ClassCopyWith<$R, $In, $Out> {
  $R call({String? id, String? name, String? key, bool? autoAccept});
  MyDeviceCopyWith<$R2, $In, $Out2> $chain<$R2, $Out2>(Then<$Out2, $R2> t);
}

class _MyDeviceCopyWithImpl<$R, $Out>
    extends ClassCopyWithBase<$R, MyDevice, $Out>
    implements MyDeviceCopyWith<$R, MyDevice, $Out> {
  _MyDeviceCopyWithImpl(super.value, super.then, super.then2);

  @override
  late final ClassMapperBase<MyDevice> $mapper =
      MyDeviceMapper.ensureInitialized();
  @override
  $R call({String? id, String? name, String? key, bool? autoAccept}) => $apply(
    FieldCopyWithData({
      if (id != null) #id: id,
      if (name != null) #name: name,
      if (key != null) #key: key,
      if (autoAccept != null) #autoAccept: autoAccept,
    }),
  );
  @override
  MyDevice $make(CopyWithData data) => MyDevice(
    id: data.get(#id, or: $value.id),
    name: data.get(#name, or: $value.name),
    key: data.get(#key, or: $value.key),
    autoAccept: data.get(#autoAccept, or: $value.autoAccept),
  );

  @override
  MyDeviceCopyWith<$R2, MyDevice, $Out2> $chain<$R2, $Out2>(
    Then<$Out2, $R2> t,
  ) => _MyDeviceCopyWithImpl<$R2, $Out2>($value, $cast, t);
}

class MyDevicesConfigMapper extends ClassMapperBase<MyDevicesConfig> {
  MyDevicesConfigMapper._();

  static MyDevicesConfigMapper? _instance;
  static MyDevicesConfigMapper ensureInitialized() {
    if (_instance == null) {
      MapperContainer.globals.use(_instance = MyDevicesConfigMapper._());
    }
    return _instance!;
  }

  @override
  final String id = 'MyDevicesConfig';

  static String _$server(MyDevicesConfig v) => v.server;
  static const Field<MyDevicesConfig, String> _f$server = Field(
    'server',
    _$server,
    opt: true,
    def: '',
  );
  static String _$stunUrl(MyDevicesConfig v) => v.stunUrl;
  static const Field<MyDevicesConfig, String> _f$stunUrl = Field(
    'stunUrl',
    _$stunUrl,
    opt: true,
    def: 'stun:stun.localsend.org:3478',
  );
  static String _$turnUrl(MyDevicesConfig v) => v.turnUrl;
  static const Field<MyDevicesConfig, String> _f$turnUrl = Field(
    'turnUrl',
    _$turnUrl,
    opt: true,
    def: '',
  );
  static String _$turnUsername(MyDevicesConfig v) => v.turnUsername;
  static const Field<MyDevicesConfig, String> _f$turnUsername = Field(
    'turnUsername',
    _$turnUsername,
    opt: true,
    def: '',
  );
  static String _$turnPassword(MyDevicesConfig v) => v.turnPassword;
  static const Field<MyDevicesConfig, String> _f$turnPassword = Field(
    'turnPassword',
    _$turnPassword,
    opt: true,
    def: '',
  );
  static bool _$useLocalNetwork(MyDevicesConfig v) => v.useLocalNetwork;
  static const Field<MyDevicesConfig, bool> _f$useLocalNetwork = Field(
    'useLocalNetwork',
    _$useLocalNetwork,
    opt: true,
    def: true,
  );

  @override
  final MappableFields<MyDevicesConfig> fields = const {
    #server: _f$server,
    #stunUrl: _f$stunUrl,
    #turnUrl: _f$turnUrl,
    #turnUsername: _f$turnUsername,
    #turnPassword: _f$turnPassword,
    #useLocalNetwork: _f$useLocalNetwork,
  };

  static MyDevicesConfig _instantiate(DecodingData data) {
    return MyDevicesConfig(
      server: data.dec(_f$server),
      stunUrl: data.dec(_f$stunUrl),
      turnUrl: data.dec(_f$turnUrl),
      turnUsername: data.dec(_f$turnUsername),
      turnPassword: data.dec(_f$turnPassword),
      useLocalNetwork: data.dec(_f$useLocalNetwork),
    );
  }

  @override
  final Function instantiate = _instantiate;

  static MyDevicesConfig fromJson(Map<String, dynamic> map) {
    return ensureInitialized().decodeMap<MyDevicesConfig>(map);
  }

  static MyDevicesConfig deserialize(String json) {
    return ensureInitialized().decodeJson<MyDevicesConfig>(json);
  }
}

mixin MyDevicesConfigMappable {
  String serialize() {
    return MyDevicesConfigMapper.ensureInitialized()
        .encodeJson<MyDevicesConfig>(this as MyDevicesConfig);
  }

  Map<String, dynamic> toJson() {
    return MyDevicesConfigMapper.ensureInitialized().encodeMap<MyDevicesConfig>(
      this as MyDevicesConfig,
    );
  }

  MyDevicesConfigCopyWith<MyDevicesConfig, MyDevicesConfig, MyDevicesConfig>
  get copyWith =>
      _MyDevicesConfigCopyWithImpl<MyDevicesConfig, MyDevicesConfig>(
        this as MyDevicesConfig,
        $identity,
        $identity,
      );
  @override
  String toString() {
    return MyDevicesConfigMapper.ensureInitialized().stringifyValue(
      this as MyDevicesConfig,
    );
  }

  @override
  bool operator ==(Object other) {
    return MyDevicesConfigMapper.ensureInitialized().equalsValue(
      this as MyDevicesConfig,
      other,
    );
  }

  @override
  int get hashCode {
    return MyDevicesConfigMapper.ensureInitialized().hashValue(
      this as MyDevicesConfig,
    );
  }
}

extension MyDevicesConfigValueCopy<$R, $Out>
    on ObjectCopyWith<$R, MyDevicesConfig, $Out> {
  MyDevicesConfigCopyWith<$R, MyDevicesConfig, $Out> get $asMyDevicesConfig =>
      $base.as((v, t, t2) => _MyDevicesConfigCopyWithImpl<$R, $Out>(v, t, t2));
}

abstract class MyDevicesConfigCopyWith<$R, $In extends MyDevicesConfig, $Out>
    implements ClassCopyWith<$R, $In, $Out> {
  $R call({
    String? server,
    String? stunUrl,
    String? turnUrl,
    String? turnUsername,
    String? turnPassword,
    bool? useLocalNetwork,
  });
  MyDevicesConfigCopyWith<$R2, $In, $Out2> $chain<$R2, $Out2>(
    Then<$Out2, $R2> t,
  );
}

class _MyDevicesConfigCopyWithImpl<$R, $Out>
    extends ClassCopyWithBase<$R, MyDevicesConfig, $Out>
    implements MyDevicesConfigCopyWith<$R, MyDevicesConfig, $Out> {
  _MyDevicesConfigCopyWithImpl(super.value, super.then, super.then2);

  @override
  late final ClassMapperBase<MyDevicesConfig> $mapper =
      MyDevicesConfigMapper.ensureInitialized();
  @override
  $R call({
    String? server,
    String? stunUrl,
    String? turnUrl,
    String? turnUsername,
    String? turnPassword,
    bool? useLocalNetwork,
  }) => $apply(
    FieldCopyWithData({
      if (server != null) #server: server,
      if (stunUrl != null) #stunUrl: stunUrl,
      if (turnUrl != null) #turnUrl: turnUrl,
      if (turnUsername != null) #turnUsername: turnUsername,
      if (turnPassword != null) #turnPassword: turnPassword,
      if (useLocalNetwork != null) #useLocalNetwork: useLocalNetwork,
    }),
  );
  @override
  MyDevicesConfig $make(CopyWithData data) => MyDevicesConfig(
    server: data.get(#server, or: $value.server),
    stunUrl: data.get(#stunUrl, or: $value.stunUrl),
    turnUrl: data.get(#turnUrl, or: $value.turnUrl),
    turnUsername: data.get(#turnUsername, or: $value.turnUsername),
    turnPassword: data.get(#turnPassword, or: $value.turnPassword),
    useLocalNetwork: data.get(#useLocalNetwork, or: $value.useLocalNetwork),
  );

  @override
  MyDevicesConfigCopyWith<$R2, MyDevicesConfig, $Out2> $chain<$R2, $Out2>(
    Then<$Out2, $R2> t,
  ) => _MyDevicesConfigCopyWithImpl<$R2, $Out2>($value, $cast, t);
}

